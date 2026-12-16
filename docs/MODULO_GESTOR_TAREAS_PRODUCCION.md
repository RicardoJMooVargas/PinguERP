# Módulo: Gestor de Tareas y Cola de Producción

## 1. Propósito

El **Gestor de Tareas y Cola de Producción** permite administrar de forma centralizada la cola de órdenes en **PinguERP**, enfocándose en producciones personalizadas. Su objetivo es dar visibilidad inmediata sobre:

- **Qué pedidos están activos** (sin importar si nacieron en una cotización o ya pasaron a venta).
- **En qué estado operativo y documental se encuentran**.
- **En qué orden deben producirse**, calculado automáticamente según reglas de negocio de prioridad.

---

## 2. Concepto de "Pedido Activo" (Unidad Central)

Un **pedido activo** es la unidad de trabajo que representa un requerimiento de producción para un cliente. No se duplica al avanzar en el flujo comercial; evoluciona a través de los documentos del sistema:

1. **Cotización (Origen):** El pedido existe como solicitud/propuesta activa. Puede requerir diseño, validación o estar en espera de aprobación.
2. **Venta (Conversión):** La cotización se convierte en venta formal. El pedido mantiene su identidad, pero adquiere compromiso comercial.
3. **Pago (Sub-estado financiero dentro de la Venta):** El pedido registra un pago (anticipo o pago total), lo que dispara la prioridad máxima en la cola.

### Estados Operativos de Producción

Independientemente del documento comercial (Cotización o Venta), cada pedido activo maneja un estado en la cola de producción:

| Estado | Descripción |
| :--- | :--- |
| `Pendiente` | Pedido registrado (en cotización o venta), aún sin iniciar producción. |
| `En Producción` | Orden actualmente en proceso de fabricación/personalización. |
| `En Pausa / Esperando` | Detenido temporalmente (falta de material, confirmación del cliente, etc.). |
| `Terminado` | Producción finalizada, listo para entrega. |
| `Entregado` | Pedido entregado al cliente (sale de la cola activa). |
| `Cancelado` | Pedido anulado (sale de la cola activa). |

---

## 3. Sistema de Priorización Automática

La cola de producción se ordena automáticamente de mayor a menor prioridad mediante un **puntaje compuesto (`priority_score`)**. Existen **4 factores principales** que aumentan la prioridad por defecto:

### Factores de Prioridad (en orden de impacto)

1. **Pago registrado (Prioridad Máxima):**
   - Si el pedido ya cuenta con un **pago** (especialmente pago total o anticipo confirmado), su prioridad sube al **nivel máximo**, colocándose automáticamente por delante de cualquier pedido sin pago.
2. **Conversión a Venta:**
   - Si el pedido ya se convirtió de **Cotización a Venta**, recibe un incremento significativo sobre las cotizaciones abiertas.
3. **Tiempo de entrega definido:**
   - Si el pedido tiene una **fecha/tiempo de entrega comprometido**, su prioridad aumenta conforme se acerca la fecha límite (urgencia dinámica).
   - Los pedidos sin fecha definida conservan su prioridad base sin penalización, pero ceden el paso a los que tienen compromiso de entrega próximo.
4. **Historial del cliente asignado:**
   - A mayor **cantidad de pedidos realizados por el cliente**, mayor es el bono de prioridad (reconocimiento a clientes frecuentes/recurrentes).

### Fórmula Conceptual de Ordenamiento

```text
priority_score =
    base_pago          (Máximo: +10000 si tiene pago)
  + base_venta         (+1000 si ya es Venta; 0 si es Cotización)
  + bono_entrega       (Escala dinámica según días restantes a la fecha de entrega)
  + bono_cliente       (cantidad_pedidos_cliente * peso_cliente)
  + ajuste_manual      (Opcional: fijar/destacar manualmente un pedido)
```

> **Nota:** El **ajuste manual (Destacar / Fijar)** permite al operador mover un pedido específico al inicio en casos excepcionales sin perder el cálculo automático del resto de la cola.

---

## 4. Método Eficiente de Visualización y Gestión

Para evitar perder tiempo buscando pedidos entre módulos distintos (Cotizaciones vs. Ventas), el gestor propone una **vista unificada** con dos modos complementarios:

### A. Vista Principal: Cola Priorizada (Lista Inteligente)
Ordenada por defecto de mayor a menor `priority_score`. Cada fila/tarjeta muestra de un vistazo:
- **Identificador y Origen:** `#ID` + badge (`Cotización` o `Venta`).
- **Estado de Pago:** Badge destacado (`Pagado` / `Anticipo` / `Sin pago`).
- **Cliente:** Nombre + indicador de recurrencia (ej. `12 pedidos`).
- **Tiempo de Entrega:** Fecha límite con semáforo visual (verde, amarillo, rojo si está próximo o vencido).
- **Estado Operativo:** Selector rápido para cambiar entre `Pendiente`, `En Producción`, `Terminado`, etc.

### B. Vista Secundaria: Tablero Kanban por Estado Operativo
Columnas por estado (`Pendiente` → `En Producción` → `Terminado`), manteniendo las tarjetas ordenadas internamente por prioridad dentro de cada columna.

### Filtros Rápidos
- **Solo Pagados** (prioridad máxima)
- **Solo Ventas** / **Solo Cotizaciones**
- **Con fecha de entrega próxima**
- **Por Cliente**

### Acciones Rápidas (Inline)
Desde el mismo gestor, sin necesidad de navegar a otra pantalla:
- Cambiar estado de producción.
- Destacar / fijar prioridad manualmente.
- Acceso directo al documento origen (abrir la Cotización o la Venta asociada).

---

## 5. Modelo de Datos Conceptual

| Campo | Tipo | Descripción |
| :--- | :--- | :--- |
| `id` | `UUID / INT` | Identificador único de la tarea/orden en cola. |
| `client_id` | `INT` | Referencia al cliente asignado (para consultar su historial de pedidos). |
| `source_type` | `ENUM` | `QUOTATION` (Cotización) o `SALE` (Venta). |
| `source_id` | `INT` | ID del documento origen (cotización o venta). |
| `is_converted_to_sale` | `BOOLEAN` | Indica si ya se convirtió en venta. |
| `has_payment` | `BOOLEAN` | Indica si ya tiene pago registrado (dispara prioridad máxima). |
| `due_date` | `DATETIME?` | Fecha/tiempo de entrega definido (opcional). |
| `production_status` | `ENUM` | `PENDING`, `IN_PROGRESS`, `PAUSED`, `DONE`, `DELIVERED`, `CANCELLED`. |
| `is_pinned` | `BOOLEAN` | Si fue destacado manualmente por el usuario. |
| `priority_score` | `NUMBER` | Puntaje calculado para ordenar la cola. |
