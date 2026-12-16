import { ref } from "vue";

const isMobile = ref(false);
const isTouch = ref(false);
const width = ref(1280);

let initialized = false;

function ensureInitialized() {
  if (initialized || typeof window === "undefined") return;
  initialized = true;

  const mobileMq = window.matchMedia("(max-width: 767px)");
  const touchMq = window.matchMedia("(pointer: coarse)");

  const update = () => {
    width.value = window.innerWidth;
    isMobile.value = mobileMq.matches || window.innerWidth < 768;
    isTouch.value = touchMq.matches || navigator.maxTouchPoints > 0;
  };

  update();
  mobileMq.addEventListener("change", update);
  touchMq.addEventListener("change", update);
  window.addEventListener("resize", update, { passive: true });
}

export function useViewport() {
  ensureInitialized();
  return {
    isMobile,
    isTouch,
    width,
  };
}
