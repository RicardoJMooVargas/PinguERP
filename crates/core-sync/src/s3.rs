use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::header::{AUTHORIZATION, CONTENT_TYPE};
use serde::{de::DeserializeOwned, Serialize};

use crate::engine::SyncError;

pub const DEFAULT_S3_PREFIX: &str = "pingu-sync";
pub const DEFAULT_S3_REGION: &str = "auto";

#[derive(Debug, Clone)]
pub struct S3Config {
    pub endpoint: String,
    pub bucket: String,
    pub region: String,
    pub prefix: String,
    pub access_key: String,
    pub secret_key: String,
}

#[derive(Debug, Clone)]
pub struct SigV4Headers {
    pub host: String,
    pub amz_date: String,
    pub payload_sha256: String,
    pub authorization: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListObjectsV2Page {
    pub keys: Vec<String>,
    pub is_truncated: bool,
    pub next_continuation_token: Option<String>,
}

pub fn normalize_s3_prefix(raw: Option<&str>) -> Result<String, SyncError> {
    let trimmed = raw.unwrap_or("").trim().replace('\\', "/");
    let parts: Vec<&str> = trimmed
        .split('/')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    if parts.iter().any(|s| *s == "." || *s == "..") {
        return Err(SyncError::Config(
            "La carpeta de sincronización en el bucket no puede contener '.' ni '..'.".into(),
        ));
    }
    if parts.is_empty() {
        Ok(DEFAULT_S3_PREFIX.to_string())
    } else {
        Ok(parts.join("/"))
    }
}

pub fn validate_s3_config(cfg: &S3Config) -> Result<S3Config, SyncError> {
    let endpoint = cfg.endpoint.trim().trim_end_matches('/').to_string();
    if endpoint.is_empty() {
        return Err(SyncError::Config(
            "Falta el Endpoint del bucket S3 (ej. https://<cuenta>.r2.cloudflarestorage.com).".into(),
        ));
    }
    if !endpoint.starts_with("http://") && !endpoint.starts_with("https://") {
        return Err(SyncError::Config(
            "El Endpoint del bucket S3 debe iniciar con http:// o https://.".into(),
        ));
    }
    reqwest::Url::parse(&endpoint).map_err(|e| {
        SyncError::Config(format!("Endpoint S3 inválido ({endpoint}): {e}"))
    })?;

    let bucket = cfg.bucket.trim().trim_matches('/').to_string();
    if bucket.is_empty()
        || bucket.contains('/')
        || bucket.contains('\\')
        || bucket.contains("..")
        || bucket.chars().any(char::is_whitespace)
    {
        return Err(SyncError::Config(
            "Ingresa un nombre de bucket S3 válido (sin espacios ni '/').".into(),
        ));
    }

    let region = {
        let r = cfg.region.trim();
        if r.is_empty() {
            DEFAULT_S3_REGION.to_string()
        } else {
            r.to_string()
        }
    };

    let prefix = normalize_s3_prefix(Some(&cfg.prefix))?;

    let access_key = cfg.access_key.trim().to_string();
    if access_key.is_empty() {
        return Err(SyncError::Config(
            "Falta la clave de acceso (Access Key) del bucket S3.".into(),
        ));
    }

    let secret_key = cfg.secret_key.trim().to_string();
    if secret_key.is_empty() {
        return Err(SyncError::Config(
            "Falta la clave secreta (Secret Key) del bucket S3.".into(),
        ));
    }

    Ok(S3Config {
        endpoint,
        bucket,
        region,
        prefix,
        access_key,
        secret_key,
    })
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64) * 8;
    let mut padded = data.to_vec();
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in padded.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let digest = sha256(key);
        k_block[..32].copy_from_slice(&digest);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Vec::with_capacity(64 + msg.len());
    for b in k_block {
        inner.push(b ^ 0x36);
    }
    inner.extend_from_slice(msg);
    let inner_hash = sha256(&inner);

    let mut outer = Vec::with_capacity(64 + 32);
    for b in k_block {
        outer.push(b ^ 0x5c);
    }
    outer.extend_from_slice(&inner_hash);
    sha256(&outer)
}

pub fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

/// Converts Unix epoch seconds into `(YYYYMMDDTHHMMSSZ, YYYYMMDD)` UTC strings.
pub fn format_utc_amz_date(unix_secs: i64) -> (String, String) {
    let days = unix_secs.div_euclid(86_400);
    let secs_of_day = unix_secs.rem_euclid(86_400);

    // Howard Hinnant's civil-from-days algorithm
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if month <= 2 { 1 } else { 0 };

    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let second = secs_of_day % 60;

    let date_stamp = format!("{year:04}{month:02}{day:02}");
    let amz_date = format!("{date_stamp}T{hour:02}{minute:02}{second:02}Z");
    (amz_date, date_stamp)
}

pub fn now_utc_amz_date() -> (String, String) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    format_utc_amz_date(secs)
}

pub fn aws_uri_encode(input: &str, encode_slash: bool) -> String {
    const HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        let is_unreserved = matches!(
            b,
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~'
        );
        if is_unreserved || (!encode_slash && b == b'/') {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX_UPPER[(b >> 4) as usize] as char);
            out.push(HEX_UPPER[(b & 0x0f) as usize] as char);
        }
    }
    out
}

fn percent_decode_str(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h1 = (bytes[i + 1] as char).to_digit(16);
            let h2 = (bytes[i + 2] as char).to_digit(16);
            if let (Some(a), Some(b)) = (h1, h2) {
                out.push(((a << 4) | b) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn canonicalize_url_path(raw_path: &str) -> String {
    if raw_path.is_empty() || raw_path == "/" {
        return "/".to_string();
    }
    let segments: Vec<String> = raw_path
        .split('/')
        .map(|seg| {
            let decoded = percent_decode_str(seg);
            aws_uri_encode(&decoded, true)
        })
        .collect();
    segments.join("/")
}

pub fn compute_sigv4_headers(
    method: &str,
    url: &reqwest::Url,
    region: &str,
    access_key: &str,
    secret_key: &str,
    payload: &[u8],
    amz_date: &str,
    date_stamp: &str,
) -> Result<SigV4Headers, SyncError> {
    let host_str = url
        .host_str()
        .ok_or_else(|| SyncError::Config("El endpoint S3 no tiene un host válido.".into()))?;
    let host = match url.port() {
        Some(p) => format!("{host_str}:{p}"),
        None => host_str.to_string(),
    };

    let canonical_uri = canonicalize_url_path(url.path());

    let mut query_pairs: Vec<(String, String)> = url
        .query_pairs()
        .map(|(k, v)| (aws_uri_encode(&k, true), aws_uri_encode(&v, true)))
        .collect();
    query_pairs.sort();
    let canonical_query = query_pairs
        .into_iter()
        .map(|(k, v)| format!("{k}={v}"))
        .collect::<Vec<_>>()
        .join("&");

    let payload_sha256 = hex_lower(&sha256(payload));
    let canonical_headers = format!(
        "host:{host}\nx-amz-content-sha256:{payload_sha256}\nx-amz-date:{amz_date}\n"
    );
    let signed_headers = "host;x-amz-content-sha256;x-amz-date";

    let canonical_request = format!(
        "{}\n{}\n{}\n{}\n{}\n{}",
        method.to_ascii_uppercase(),
        canonical_uri,
        canonical_query,
        canonical_headers,
        signed_headers,
        payload_sha256
    );

    let credential_scope = format!("{date_stamp}/{region}/s3/aws4_request");
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{amz_date}\n{credential_scope}\n{}",
        hex_lower(&sha256(canonical_request.as_bytes()))
    );

    let k_date = hmac_sha256(
        format!("AWS4{secret_key}").as_bytes(),
        date_stamp.as_bytes(),
    );
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, b"s3");
    let k_signing = hmac_sha256(&k_service, b"aws4_request");
    let signature = hex_lower(&hmac_sha256(&k_signing, string_to_sign.as_bytes()));

    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={access_key}/{credential_scope}, SignedHeaders={signed_headers}, Signature={signature}"
    );

    Ok(SigV4Headers {
        host,
        amz_date: amz_date.to_string(),
        payload_sha256,
        authorization,
    })
}

fn unescape_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

fn extract_xml_tag(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let rest = &xml[start..];
    let end = rest.find(&close)?;
    Some(unescape_xml(rest[..end].trim()))
}

pub fn parse_list_objects_v2_xml(xml: &str) -> ListObjectsV2Page {
    let mut keys = Vec::new();
    let mut rest = xml;
    while let Some(c_start) = rest.find("<Contents>") {
        let after_start = &rest[c_start + "<Contents>".len()..];
        let Some(c_end) = after_start.find("</Contents>") else {
            break;
        };
        let block = &after_start[..c_end];
        if let Some(key) = extract_xml_tag(block, "Key") {
            if !key.is_empty() {
                keys.push(key);
            }
        }
        rest = &after_start[c_end + "</Contents>".len()..];
    }

    let is_truncated = extract_xml_tag(xml, "IsTruncated")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let next_continuation_token = extract_xml_tag(xml, "NextContinuationToken")
        .filter(|s| !s.is_empty());

    ListObjectsV2Page {
        keys,
        is_truncated,
        next_continuation_token,
    }
}

fn extract_s3_error(status: u16, body: &str) -> SyncError {
    let code = extract_xml_tag(body, "Code");
    let msg = extract_xml_tag(body, "Message");
    match (code, msg) {
        (Some(c), Some(m)) => SyncError::Server(status, format!("{c}: {m}")),
        (Some(c), None) => SyncError::Server(status, c),
        _ => SyncError::Server(status, body.chars().take(400).collect()),
    }
}

pub struct S3Client<'a> {
    http: &'a reqwest::Client,
    cfg: S3Config,
}

impl<'a> S3Client<'a> {
    pub fn new(http: &'a reqwest::Client, cfg: S3Config) -> Result<Self, SyncError> {
        let validated = validate_s3_config(&cfg)?;
        Ok(Self {
            http,
            cfg: validated,
        })
    }

    pub fn config(&self) -> &S3Config {
        &self.cfg
    }

    pub fn workspace_key(&self, workspace_id: &str, rel_path: &str) -> String {
        let clean_rel = rel_path.trim_start_matches('/');
        format!("{}/workspaces/{workspace_id}/{clean_rel}", self.cfg.prefix)
    }

    fn bucket_url(&self) -> Result<reqwest::Url, SyncError> {
        let raw = format!(
            "{}/{}",
            self.cfg.endpoint,
            aws_uri_encode(&self.cfg.bucket, true)
        );
        reqwest::Url::parse(&raw)
            .map_err(|e| SyncError::Config(format!("URL de bucket S3 inválida: {e}")))
    }

    fn object_url(&self, key: &str) -> Result<reqwest::Url, SyncError> {
        let encoded_key = key
            .trim_start_matches('/')
            .split('/')
            .map(|seg| aws_uri_encode(seg, true))
            .collect::<Vec<_>>()
            .join("/");
        let raw = format!(
            "{}/{}/{}",
            self.cfg.endpoint,
            aws_uri_encode(&self.cfg.bucket, true),
            encoded_key
        );
        reqwest::Url::parse(&raw)
            .map_err(|e| SyncError::Config(format!("URL de objeto S3 inválida: {e}")))
    }

    async fn send_signed(
        &self,
        method: reqwest::Method,
        url: reqwest::Url,
        payload: Vec<u8>,
        content_type: Option<&str>,
    ) -> Result<reqwest::Response, SyncError> {
        let (amz_date, date_stamp) = now_utc_amz_date();
        let sig = compute_sigv4_headers(
            method.as_str(),
            &url,
            &self.cfg.region,
            &self.cfg.access_key,
            &self.cfg.secret_key,
            &payload,
            &amz_date,
            &date_stamp,
        )?;

        let mut req = self
            .http
            .request(method, url)
            .header("x-amz-date", sig.amz_date)
            .header("x-amz-content-sha256", sig.payload_sha256)
            .header(AUTHORIZATION, sig.authorization);
        if let Some(ct) = content_type {
            req = req.header(CONTENT_TYPE, ct);
        }
        if !payload.is_empty() {
            req = req.body(payload);
        }
        Ok(req.send().await?)
    }

    pub async fn test_connection(&self) -> Result<(), SyncError> {
        let mut url = self.bucket_url()?;
        let prefix = format!("{}/", self.cfg.prefix);
        url.query_pairs_mut()
            .append_pair("list-type", "2")
            .append_pair("max-keys", "1")
            .append_pair("prefix", &prefix);

        let resp = self
            .send_signed(reqwest::Method::GET, url, Vec::new(), None)
            .await?;
        let status = resp.status();
        if status.is_success() {
            Ok(())
        } else {
            let body = resp.text().await.unwrap_or_default();
            Err(extract_s3_error(status.as_u16(), &body))
        }
    }

    pub async fn list_keys(&self, full_prefix: &str) -> Result<Vec<String>, SyncError> {
        let mut all_keys = Vec::new();
        let mut continuation_token: Option<String> = None;

        loop {
            let mut url = self.bucket_url()?;
            {
                let mut qp = url.query_pairs_mut();
                qp.append_pair("list-type", "2")
                    .append_pair("prefix", full_prefix);
                if let Some(ref tok) = continuation_token {
                    qp.append_pair("continuation-token", tok);
                }
            }

            let resp = self
                .send_signed(reqwest::Method::GET, url, Vec::new(), None)
                .await?;
            let status = resp.status();
            let body = resp.text().await.unwrap_or_default();
            if !status.is_success() {
                return Err(extract_s3_error(status.as_u16(), &body));
            }

            let page = parse_list_objects_v2_xml(&body);
            all_keys.extend(page.keys);
            if page.is_truncated {
                if let Some(next_tok) = page.next_continuation_token {
                    continuation_token = Some(next_tok);
                    continue;
                }
            }
            break;
        }

        Ok(all_keys)
    }

    pub async fn get_bytes(&self, key: &str) -> Result<Option<Vec<u8>>, SyncError> {
        let url = self.object_url(key)?;
        let resp = self
            .send_signed(reqwest::Method::GET, url, Vec::new(), None)
            .await?;
        let status = resp.status();
        if status.as_u16() == 404 {
            return Ok(None);
        }
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(extract_s3_error(status.as_u16(), &body));
        }
        Ok(Some(resp.bytes().await?.to_vec()))
    }

    pub async fn put_bytes(
        &self,
        key: &str,
        bytes: Vec<u8>,
        content_type: &str,
    ) -> Result<(), SyncError> {
        let url = self.object_url(key)?;
        let resp = self
            .send_signed(reqwest::Method::PUT, url, bytes, Some(content_type))
            .await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(extract_s3_error(status.as_u16(), &body));
        }
        Ok(())
    }

    pub async fn get_json<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, SyncError> {
        match self.get_bytes(key).await? {
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            None => Ok(None),
        }
    }

    pub async fn put_json<T: Serialize>(&self, key: &str, value: &T) -> Result<(), SyncError> {
        let bytes = serde_json::to_vec(value)?;
        self.put_bytes(key, bytes, "application/json").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_and_hmac_vectors() {
        assert_eq!(
            hex_lower(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex_lower(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        // RFC 4231 test case 2
        assert_eq!(
            hex_lower(&hmac_sha256(b"Jefe", b"what do ya want for nothing?")),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn utc_date_formatting() {
        assert_eq!(
            format_utc_amz_date(0),
            ("19700101T000000Z".into(), "19700101".into())
        );
        assert_eq!(
            format_utc_amz_date(1_369_353_600),
            ("20130524T000000Z".into(), "20130524".into())
        );
    }

    #[test]
    fn sigv4_known_get_vector() {
        let url = reqwest::Url::parse(
            "https://s3.amazonaws.com/examplebucket?list-type=2&prefix=pingu-sync%2F",
        )
        .unwrap();
        let headers = compute_sigv4_headers(
            "GET",
            &url,
            "us-east-1",
            "AKIAIOSFODNN7EXAMPLE",
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            b"",
            "20130524T000000Z",
            "20130524",
        )
        .unwrap();

        assert_eq!(headers.host, "s3.amazonaws.com");
        assert_eq!(
            headers.payload_sha256,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert!(headers
            .authorization
            .starts_with("AWS4-HMAC-SHA256 Credential=AKIAIOSFODNN7EXAMPLE/20130524/us-east-1/s3/aws4_request, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature="));

        // Deterministic & port preservation check
        let port_url = reqwest::Url::parse("http://127.0.0.1:9000/mi-bucket/key.json").unwrap();
        let h_port = compute_sigv4_headers(
            "PUT",
            &port_url,
            "auto",
            "AK",
            "SK",
            b"hello",
            "20130524T000000Z",
            "20130524",
        )
        .unwrap();
        assert_eq!(h_port.host, "127.0.0.1:9000");
        assert_eq!(h_port.payload_sha256, hex_lower(&sha256(b"hello")));
    }

    #[test]
    fn parse_list_objects_v2_xml_extracts_contents_and_token() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ListBucketResult xmlns="http://s3.amazonaws.com/doc/2006-03-01/">
  <Name>mi-bucket</Name>
  <Prefix>pingu-sync/workspaces/ws1/</Prefix>
  <IsTruncated>true</IsTruncated>
  <NextContinuationToken>tok&amp;next=2</NextContinuationToken>
  <Contents>
    <Key>pingu-sync/workspaces/ws1/meta.json</Key>
    <Size>120</Size>
  </Contents>
  <Contents>
    <Key>pingu-sync/workspaces/ws1/blobs/a&amp;b.webp</Key>
    <Size>450</Size>
  </Contents>
</ListBucketResult>"#;

        let page = parse_list_objects_v2_xml(xml);
        assert_eq!(
            page.keys,
            vec![
                "pingu-sync/workspaces/ws1/meta.json",
                "pingu-sync/workspaces/ws1/blobs/a&b.webp"
            ]
        );
        assert!(page.is_truncated);
        assert_eq!(page.next_continuation_token.as_deref(), Some("tok&next=2"));
    }

    #[test]
    fn normalize_s3_prefix_cases() {
        assert_eq!(normalize_s3_prefix(None).unwrap(), "pingu-sync");
        assert_eq!(normalize_s3_prefix(Some("   ")).unwrap(), "pingu-sync");
        assert_eq!(
            normalize_s3_prefix(Some("/empresa/sync/")).unwrap(),
            "empresa/sync"
        );
        assert_eq!(normalize_s3_prefix(Some(r"a\\b\c")).unwrap(), "a/b/c");
        assert!(normalize_s3_prefix(Some("../escape")).is_err());
    }
}
