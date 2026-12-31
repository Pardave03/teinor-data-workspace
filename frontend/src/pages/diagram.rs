use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, Url};
use yew::prelude::*;

use crate::api;
use crate::models::{DatabaseTreeResponse, LineageEdge, QueryHistoryItem};

#[derive(Properties, PartialEq)]
pub struct DiagramPageProps {
    pub db_tree: Option<DatabaseTreeResponse>,
    pub active_role: String,
    pub on_notify: Callback<String>,
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn trigger_download(filename: &str, content: &str, mime: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or("No window")?;
    let document = window.document().ok_or("No document")?;
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));
    let opts = BlobPropertyBag::new();
    opts.set_type(mime);
    let blob = Blob::new_with_str_sequence_and_options(&parts, &opts)
        .map_err(|_| "No se pudo crear Blob".to_string())?;
    let url = Url::create_object_url_with_blob(&blob)
        .map_err(|_| "No se pudo crear URL de descarga".to_string())?;

    let el = document
        .create_element("a")
        .map_err(|_| "No se pudo crear enlace".to_string())?;
    let anchor: HtmlAnchorElement = el
        .dyn_into()
        .map_err(|_| "Elemento inválido".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = Url::revoke_object_url(&url);
    Ok(())
}

fn build_drawio_xml(tables_summary: &str, last_sql: &str, role: &str) -> String {
    let tbl_xml = xml_escape(tables_summary);
    let sql_xml = xml_escape(last_sql);
    let role_xml = xml_escape(role);
    format!(
        r#"<mxfile host="app.diagrams.net" agent="TEINOR-Rust" version="24.7.0" type="device">
  <diagram id="flujo-harold-teinor" name="Flujo TEINOR - Workspaces y SQL">
    <mxGraphModel dx="1480" dy="860" grid="1" gridSize="10" guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="1" pageScale="1" pageWidth="1600" pageHeight="960" math="0" shadow="0">
      <root>
        <mxCell id="0" />
        <mxCell id="1" parent="0" />
        <mxCell id="title" value="TEINOR Data Workspace (Yew + FastAPI) — Flujo de Workspaces, Contexto SQL, Ejecución y Resultados" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#0F172A;strokeColor=#1E293B;fontColor=#F8FAFC;fontSize=15;fontStyle=1;" vertex="1" parent="1">
          <mxGeometry x="30" y="20" width="1520" height="44" as="geometry" />
        </mxCell>
        <mxCell id="lane-u" value="1. USUARIO" style="swimlane;horizontal=0;whiteSpace=wrap;html=1;fillColor=#EFF6FF;strokeColor=#93C5FD;fontColor=#1E3A8A;fontStyle=1;startSize=40;" vertex="1" parent="1">
          <mxGeometry x="30" y="80" width="1520" height="175" as="geometry" />
        </mxCell>
        <mxCell id="u1" value="INICIO&#xa;Abre TEINOR" style="ellipse;whiteSpace=wrap;html=1;fillColor=#1D6FDC;strokeColor=#1E40AF;fontColor=#FFFFFF;fontStyle=1;" vertex="1" parent="lane-u">
          <mxGeometry x="65" y="50" width="110" height="72" as="geometry" />
        </mxCell>
        <mxCell id="u2" value="Crea pestaña SQL&#xa;Workspaces" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DBEAFE;strokeColor=#2563EB;fontColor=#1E3A8A;" vertex="1" parent="lane-u">
          <mxGeometry x="220" y="50" width="160" height="72" as="geometry" />
        </mxCell>
        <mxCell id="u3" value="Elige Contexto&#xa;Base: teinor_rust.db&#xa;Esquema: Bronze/Silver/Gold&#xa;Rol: {role_xml}" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DBEAFE;strokeColor=#2563EB;fontColor=#1E3A8A;" vertex="1" parent="lane-u">
          <mxGeometry x="430" y="38" width="205" height="96" as="geometry" />
        </mxCell>
        <mxCell id="u4" value="Escribe consulta SQL&#xa;{sql_xml}" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DBEAFE;strokeColor=#2563EB;fontColor=#1E3A8A;" vertex="1" parent="lane-u">
          <mxGeometry x="685" y="42" width="230" height="88" as="geometry" />
        </mxCell>
        <mxCell id="u5" value="Revisa Tabla,&#xa;Gráfico SVG y&#xa;Query Profile" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DCFCE7;strokeColor=#16A34A;fontColor=#14532D;" vertex="1" parent="lane-u">
          <mxGeometry x="1080" y="48" width="180" height="76" as="geometry" />
        </mxCell>
        <mxCell id="u6" value="FIN&#xa;Guarda / Exporta" style="ellipse;whiteSpace=wrap;html=1;fillColor=#15803D;strokeColor=#14532D;fontColor=#FFFFFF;fontStyle=1;" vertex="1" parent="lane-u">
          <mxGeometry x="1335" y="48" width="125" height="76" as="geometry" />
        </mxCell>
        <mxCell id="lane-fe" value="2. FRONTEND RUST (Yew / WASM)" style="swimlane;horizontal=0;whiteSpace=wrap;html=1;fillColor=#F0FDF4;strokeColor=#86EFAC;fontColor=#14532D;fontStyle=1;startSize=40;" vertex="1" parent="1">
          <mxGeometry x="30" y="255" width="1520" height="170" as="geometry" />
        </mxCell>
        <mxCell id="f1" value="WorkTab::Sql con&#xa;schema_context propio" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DCFCE7;strokeColor=#16A34A;fontColor=#14532D;" vertex="1" parent="lane-fe">
          <mxGeometry x="220" y="45" width="170" height="76" as="geometry" />
        </mxCell>
        <mxCell id="f2" value="Filtra tablas reales del&#xa;esquema activo" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DCFCE7;strokeColor=#16A34A;fontColor=#14532D;" vertex="1" parent="lane-fe">
          <mxGeometry x="445" y="45" width="185" height="76" as="geometry" />
        </mxCell>
        <mxCell id="f3" value="POST /api/query/execute&#xa;+ X-Teinor-Role&#xa;+ schema_context" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DCFCE7;strokeColor=#16A34A;fontColor=#14532D;" vertex="1" parent="lane-fe">
          <mxGeometry x="710" y="42" width="195" height="82" as="geometry" />
        </mxCell>
        <mxCell id="f4" value="Renderiza resultados&#xa;y Diagrama SVG nativo" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DCFCE7;strokeColor=#16A34A;fontColor=#14532D;" vertex="1" parent="lane-fe">
          <mxGeometry x="1080" y="45" width="185" height="76" as="geometry" />
        </mxCell>
        <mxCell id="lane-be" value="3. BACKEND PYTHON (FastAPI)" style="swimlane;horizontal=0;whiteSpace=wrap;html=1;fillColor=#FFFBEB;strokeColor=#FCD34D;fontColor=#92400E;fontStyle=1;startSize=40;" vertex="1" parent="1">
          <mxGeometry x="30" y="425" width="1520" height="205" as="geometry" />
        </mxCell>
        <mxCell id="b1" value="¿Rol RBAC&#xa;autorizado?" style="rhombus;whiteSpace=wrap;html=1;fillColor=#FEF3C7;strokeColor=#D97706;fontColor=#92400E;fontStyle=1;" vertex="1" parent="lane-be">
          <mxGeometry x="250" y="40" width="130" height="94" as="geometry" />
        </mxCell>
        <mxCell id="b1e" value="HTTP 403&#xa;Acceso denegado" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#FEE2E2;strokeColor=#DC2626;fontColor=#991B1B;" vertex="1" parent="lane-be">
          <mxGeometry x="70" y="122" width="135" height="58" as="geometry" />
        </mxCell>
        <mxCell id="b2" value="¿SQL y esquema&#xa;válidos?" style="rhombus;whiteSpace=wrap;html=1;fillColor=#FEF3C7;strokeColor=#D97706;fontColor=#92400E;fontStyle=1;" vertex="1" parent="lane-be">
          <mxGeometry x="485" y="40" width="140" height="94" as="geometry" />
        </mxCell>
        <mxCell id="b2e" value="HTTP 400&#xa;Error SQL / Contexto" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#FEE2E2;strokeColor=#DC2626;fontColor=#991B1B;" vertex="1" parent="lane-be">
          <mxGeometry x="470" y="146" width="170" height="44" as="geometry" />
        </mxCell>
        <mxCell id="b3" value="Ejecuta SQL en SQLite&#xa;+ EXPLAIN QUERY PLAN&#xa;+ actualiza catálogo" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DCFCE7;strokeColor=#16A34A;fontColor=#14532D;" vertex="1" parent="lane-be">
          <mxGeometry x="720" y="46" width="210" height="86" as="geometry" />
        </mxCell>
        <mxCell id="b4" value="Devuelve JSON 200 OK&#xa;(database, schema, rows, ms)" style="rounded=1;whiteSpace=wrap;html=1;fillColor=#DBEAFE;strokeColor=#2563EB;fontColor=#1E3A8A;" vertex="1" parent="lane-be">
          <mxGeometry x="1070" y="48" width="210" height="80" as="geometry" />
        </mxCell>
        <mxCell id="lane-db" value="4. SQLITE (teinor_rust.db)" style="swimlane;horizontal=0;whiteSpace=wrap;html=1;fillColor=#F5F3FF;strokeColor=#C4B5FD;fontColor=#4C1D95;fontStyle=1;startSize=40;" vertex="1" parent="1">
          <mxGeometry x="30" y="630" width="1520" height="165" as="geometry" />
        </mxCell>
        <mxCell id="d1" value="datasets_catalog&#xa;Capas Bronze / Silver / Gold" style="shape=cylinder3;whiteSpace=wrap;html=1;boundedLbl=1;size=12;fillColor=#EDE9FE;strokeColor=#7C3AED;fontColor=#4C1D95;" vertex="1" parent="lane-db">
          <mxGeometry x="455" y="30" width="210" height="100" as="geometry" />
        </mxCell>
        <mxCell id="d2" value="Tablas activas:&#xa;{tbl_xml}" style="shape=cylinder3;whiteSpace=wrap;html=1;boundedLbl=1;size=12;fillColor=#EDE9FE;strokeColor=#7C3AED;fontColor=#4C1D95;" vertex="1" parent="lane-db">
          <mxGeometry x="720" y="25" width="225" height="110" as="geometry" />
        </mxCell>
        <mxCell id="d3" value="query_history&#xa;saved_queries&#xa;table_snapshots" style="shape=cylinder3;whiteSpace=wrap;html=1;boundedLbl=1;size=12;fillColor=#EDE9FE;strokeColor=#7C3AED;fontColor=#4C1D95;" vertex="1" parent="lane-db">
          <mxGeometry x="1070" y="30" width="210" height="100" as="geometry" />
        </mxCell>
        <mxCell id="c1" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="u1" target="u2" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c2" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="u2" target="u3" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c3" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="u3" target="u4" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c4" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="u2" target="f1" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c5" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="u3" target="f2" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c6" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="u4" target="f3" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c7" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="f3" target="b1" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c8" value="No" style="edgeStyle=orthogonalEdgeStyle;html=1;strokeColor=#DC2626;" edge="1" source="b1" target="b1e" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c9" value="Sí" style="edgeStyle=orthogonalEdgeStyle;html=1;strokeColor=#16A34A;" edge="1" source="b1" target="b2" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c10" value="No" style="edgeStyle=orthogonalEdgeStyle;html=1;strokeColor=#DC2626;" edge="1" source="b2" target="b2e" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c11" value="Sí" style="edgeStyle=orthogonalEdgeStyle;html=1;strokeColor=#16A34A;" edge="1" source="b2" target="b3" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c12" style="edgeStyle=orthogonalEdgeStyle;html=1;strokeColor=#7C3AED;" edge="1" source="b2" target="d1" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c13" style="edgeStyle=orthogonalEdgeStyle;html=1;strokeColor=#7C3AED;" edge="1" source="b3" target="d2" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c14" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="b3" target="b4" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c15" style="edgeStyle=orthogonalEdgeStyle;html=1;strokeColor=#7C3AED;" edge="1" source="b4" target="d3" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c16" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="b4" target="f4" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c17" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="f4" target="u5" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
        <mxCell id="c18" style="edgeStyle=orthogonalEdgeStyle;html=1;" edge="1" source="u5" target="u6" parent="1"><mxGeometry relative="1" as="geometry" /></mxCell>
      </root>
    </mxGraphModel>
  </diagram>
</mxfile>"#
    )
}

fn build_standalone_svg(
    bronze: &[String],
    silver: &[String],
    gold: &[String],
    last_sql: &str,
    role: &str,
) -> String {
    let b_txt = if bronze.is_empty() { "vacío".to_string() } else { bronze.join(", ") };
    let s_txt = if silver.is_empty() { "vacío".to_string() } else { silver.join(", ") };
    let g_txt = if gold.is_empty() { "vacío".to_string() } else { gold.join(", ") };
    let short_sql: String = last_sql.chars().take(42).collect();
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1160 660" width="1160" height="660" style="font-family: Segoe UI, Arial, sans-serif; background: #0d1117;">
  <defs>
    <marker id="arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#60a5fa" />
    </marker>
    <marker id="arrow-ok" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#34d399" />
    </marker>
    <marker id="arrow-err" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 10 5 L 0 9 z" fill="#f87171" />
    </marker>
  </defs>
  <rect x="16" y="14" width="1128" height="42" rx="8" fill="#131922" stroke="#253042" />
  <text x="580" y="40" text-anchor="middle" fill="#f8fafc" font-size="15" font-weight="700">TEINOR Data Workspace (Yew + FastAPI) — Flujo de Workspaces, Contexto SQL, Ejecución y Datos</text>

  <!-- Carril 1: Usuario -->
  <rect x="16" y="68" width="1128" height="128" rx="8" fill="#111a2b" stroke="#1e3a5f" />
  <text x="32" y="90" fill="#93c5fd" font-size="11" font-weight="700">1. USUARIO (HAROLD / ANALISTA)</text>
  <rect x="34" y="106" width="110" height="68" rx="34" fill="#1d6fdc" stroke="#60a5fa" />
  <text x="89" y="137" text-anchor="middle" fill="#fff" font-size="12" font-weight="700">INICIO</text>
  <text x="89" y="154" text-anchor="middle" fill="#dbeafe" font-size="10">Workspaces</text>

  <rect x="180" y="106" width="165" height="68" rx="8" fill="#17253d" stroke="#3b82f6" />
  <text x="262" y="132" text-anchor="middle" fill="#f8fafc" font-size="11.5" font-weight="600">Contexto de Pestaña</text>
  <text x="262" y="149" text-anchor="middle" fill="#93c5fd" font-size="10">teinor_rust.db · Rol: {role}</text>
  <text x="262" y="164" text-anchor="middle" fill="#93c5fd" font-size="10">Esquema: bronze/silver/gold</text>

  <rect x="382" y="106" width="220" height="68" rx="8" fill="#17253d" stroke="#3b82f6" />
  <text x="492" y="132" text-anchor="middle" fill="#f8fafc" font-size="11.5" font-weight="600">Escribe y Ejecuta SQL</text>
  <text x="492" y="151" text-anchor="middle" fill="#cbd5e1" font-size="10">{short_sql}</text>

  <rect x="750" y="106" width="190" height="68" rx="8" fill="#112b22" stroke="#10b981" />
  <text x="845" y="132" text-anchor="middle" fill="#ecfdf5" font-size="11.5" font-weight="600">Resultados y Análisis</text>
  <text x="845" y="150" text-anchor="middle" fill="#6ee7b7" font-size="10">Tabla · Gráfico SVG · Profile</text>

  <rect x="985" y="106" width="135" height="68" rx="34" fill="#15803d" stroke="#34d399" />
  <text x="1052" y="137" text-anchor="middle" fill="#fff" font-size="12" font-weight="700">FIN</text>
  <text x="1052" y="154" text-anchor="middle" fill="#dcfce7" font-size="10">Guardar / Exportar</text>

  <!-- Carril 2: Frontend Rust -->
  <rect x="16" y="208" width="1128" height="122" rx="8" fill="#101f1b" stroke="#1f4d3f" />
  <text x="32" y="230" fill="#6ee7b7" font-size="11" font-weight="700">2. FRONTEND 100% RUST (YEW + WEBASSEMBLY)</text>
  <rect x="180" y="246" width="185" height="66" rx="8" fill="#132a23" stroke="#10b981" />
  <text x="272" y="274" text-anchor="middle" fill="#ecfdf5" font-size="11" font-weight="600">WorkTab::Sql</text>
  <text x="272" y="292" text-anchor="middle" fill="#a7f3d0" font-size="10">Filtra tablas del esquema</text>

  <rect x="415" y="246" width="225" height="66" rx="8" fill="#132a23" stroke="#10b981" />
  <text x="527" y="271" text-anchor="middle" fill="#ecfdf5" font-size="11" font-weight="600">POST /api/query/execute</text>
  <text x="527" y="288" text-anchor="middle" fill="#a7f3d0" font-size="10">sql + limit + schema_context</text>
  <text x="527" y="302" text-anchor="middle" fill="#a7f3d0" font-size="9.5">Header: X-Teinor-Role</text>

  <rect x="750" y="246" width="190" height="66" rx="8" fill="#132a23" stroke="#10b981" />
  <text x="845" y="274" text-anchor="middle" fill="#ecfdf5" font-size="11" font-weight="600">Render Nativo Rust</text>
  <text x="845" y="292" text-anchor="middle" fill="#a7f3d0" font-size="10">Tabla, SVG y Diagrama</text>

  <!-- Carril 3: Backend FastAPI -->
  <rect x="16" y="342" width="1128" height="142" rx="8" fill="#211b10" stroke="#5c4318" />
  <text x="32" y="364" fill="#fcd34d" font-size="11" font-weight="700">3. BACKEND PYTHON (FASTAPI + SQLITE)</text>
  <polygon points="240,378 320,418 240,458 160,418" fill="#2d2310" stroke="#f59e0b" stroke-width="1.5" />
  <text x="240" y="414" text-anchor="middle" fill="#fde68a" font-size="10.5" font-weight="700">¿RBAC</text>
  <text x="240" y="428" text-anchor="middle" fill="#fde68a" font-size="10.5" font-weight="700">válido?</text>

  <rect x="34" y="416" width="102" height="52" rx="6" fill="#3a1618" stroke="#ef4444" />
  <text x="85" y="439" text-anchor="middle" fill="#fecaca" font-size="10.5" font-weight="700">HTTP 403</text>
  <text x="85" y="454" text-anchor="middle" fill="#fca5a5" font-size="9.5">Bloqueado</text>

  <polygon points="465,378 555,418 465,458 375,418" fill="#2d2310" stroke="#f59e0b" stroke-width="1.5" />
  <text x="465" y="413" text-anchor="middle" fill="#fde68a" font-size="10" font-weight="700">¿SQL y esquema</text>
  <text x="465" y="427" text-anchor="middle" fill="#fde68a" font-size="10" font-weight="700">coinciden?</text>

  <rect x="605" y="384" width="185" height="68" rx="8" fill="#132a23" stroke="#10b981" />
  <text x="697" y="410" text-anchor="middle" fill="#ecfdf5" font-size="11" font-weight="600">Motor SQLite Rust</text>
  <text x="697" y="427" text-anchor="middle" fill="#a7f3d0" font-size="10">Ejecuta SELECT / DDL</text>
  <text x="697" y="442" text-anchor="middle" fill="#a7f3d0" font-size="9.5">+ EXPLAIN QUERY PLAN</text>

  <rect x="835" y="384" width="230" height="68" rx="8" fill="#17253d" stroke="#3b82f6" />
  <text x="950" y="410" text-anchor="middle" fill="#f8fafc" font-size="11" font-weight="600">JSON 200 OK + Auditoría</text>
  <text x="950" y="427" text-anchor="middle" fill="#93c5fd" font-size="10">database + schema_context</text>
  <text x="950" y="442" text-anchor="middle" fill="#93c5fd" font-size="9.5">rows + duration_ms + snapshot</text>

  <!-- Carril 4: Datos SQLite -->
  <rect x="16" y="496" width="1128" height="148" rx="8" fill="#191326" stroke="#4c1d95" />
  <text x="32" y="518" fill="#c4b5fd" font-size="11" font-weight="700">4. CAPA DE DATOS MEDALLION (SQLITE · TEINOR_RUST.DB EN VIVO)</text>

  <rect x="46" y="534" width="295" height="90" rx="10" fill="#241b35" stroke="#f59e0b" />
  <text x="64" y="558" fill="#fde68a" font-size="12" font-weight="700">BRONZE (Crudo / CSV)</text>
  <text x="64" y="582" fill="#e2e8f0" font-size="11">{b_txt}</text>
  <text x="64" y="606" fill="#94a3b8" font-size="10">Snapshots Time Travel activos</text>

  <rect x="415" y="534" width="295" height="90" rx="10" fill="#241b35" stroke="#94a3b8" />
  <text x="433" y="558" fill="#e2e8f0" font-size="12" font-weight="700">SILVER (Depurado / Pipelines)</text>
  <text x="433" y="582" fill="#e2e8f0" font-size="11">{s_txt}</text>
  <text x="433" y="606" fill="#94a3b8" font-size="10">Transformaciones SQL declarativas</text>

  <rect x="784" y="534" width="320" height="90" rx="10" fill="#241b35" stroke="#10b981" />
  <text x="802" y="558" fill="#6ee7b7" font-size="12" font-weight="700">GOLD (Analítica / BI / Agentes)</text>
  <text x="802" y="582" fill="#e2e8f0" font-size="11">{g_txt}</text>
  <text x="802" y="606" fill="#94a3b8" font-size="10">Dashboards SVG + Semantic Views + ML</text>

  <!-- Flechas -->
  <line x1="144" y1="140" x2="180" y2="140" stroke="#60a5fa" stroke-width="2" marker-end="url(#arrow)" />
  <line x1="345" y1="140" x2="382" y2="140" stroke="#60a5fa" stroke-width="2" marker-end="url(#arrow)" />
  <line x1="262" y1="174" x2="262" y2="246" stroke="#34d399" stroke-width="1.8" marker-end="url(#arrow-ok)" />
  <line x1="492" y1="174" x2="492" y2="246" stroke="#34d399" stroke-width="1.8" marker-end="url(#arrow-ok)" />
  <line x1="527" y1="312" x2="240" y2="378" stroke="#60a5fa" stroke-width="1.8" marker-end="url(#arrow)" />
  <line x1="160" y1="418" x2="136" y2="442" stroke="#f87171" stroke-width="1.8" marker-end="url(#arrow-err)" />
  <line x1="320" y1="418" x2="375" y2="418" stroke="#34d399" stroke-width="1.8" marker-end="url(#arrow-ok)" />
  <line x1="555" y1="418" x2="605" y2="418" stroke="#34d399" stroke-width="1.8" marker-end="url(#arrow-ok)" />
  <line x1="697" y1="452" x2="697" y2="534" stroke="#60a5fa" stroke-width="1.8" marker-end="url(#arrow)" />
  <line x1="790" y1="418" x2="835" y2="418" stroke="#60a5fa" stroke-width="1.8" marker-end="url(#arrow)" />
  <line x1="880" y1="384" x2="845" y2="312" stroke="#34d399" stroke-width="1.8" marker-end="url(#arrow-ok)" />
  <line x1="845" y1="246" x2="845" y2="174" stroke="#34d399" stroke-width="1.8" marker-end="url(#arrow-ok)" />
  <line x1="940" y1="140" x2="985" y2="140" stroke="#34d399" stroke-width="2" marker-end="url(#arrow-ok)" />
  <line x1="341" y1="579" x2="415" y2="579" stroke="#34d399" stroke-width="2" marker-end="url(#arrow-ok)" />
  <line x1="710" y1="579" x2="784" y2="579" stroke="#34d399" stroke-width="2" marker-end="url(#arrow-ok)" />
</svg>"##,
        role = xml_escape(role),
        short_sql = xml_escape(&short_sql),
        b_txt = xml_escape(&b_txt),
        s_txt = xml_escape(&s_txt),
        g_txt = xml_escape(&g_txt),
    )
}

#[function_component(DiagramPage)]
pub fn diagram_page(props: &DiagramPageProps) -> Html {
    let lineage = use_state(Vec::<LineageEdge>::new);
    let last_query = use_state(|| None::<QueryHistoryItem>);

    {
        let lineage = lineage.clone();
        let last_query = last_query.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(edges) = api::get_lineage().await {
                    lineage.set(edges);
                }
                if let Ok(hist) = api::get_query_history("", "", 1).await {
                    last_query.set(hist.items.into_iter().next());
                }
            });
            || ()
        });
    }

    let bronze = props.db_tree.as_ref().map(|t| t.tables_for("bronze").to_vec()).unwrap_or_default();
    let silver = props.db_tree.as_ref().map(|t| t.tables_for("silver").to_vec()).unwrap_or_default();
    let gold = props.db_tree.as_ref().map(|t| t.tables_for("gold").to_vec()).unwrap_or_default();

    let tables_summary = format!(
        "bronze: {} | silver: {} | gold: {}",
        if bronze.is_empty() { "-".to_string() } else { bronze.join(", ") },
        if silver.is_empty() { "-".to_string() } else { silver.join(", ") },
        if gold.is_empty() { "-".to_string() } else { gold.join(", ") },
    );

    let last_sql_text = last_query
        .as_ref()
        .map(|q| q.query_text.clone())
        .unwrap_or_else(|| "SELECT * FROM ventas LIMIT 25;".to_string());

    let svg_markup = build_standalone_svg(&bronze, &silver, &gold, &last_sql_text, &props.active_role);

    let on_download_drawio = {
        let tables_summary = tables_summary.clone();
        let last_sql_text = last_sql_text.clone();
        let role = props.active_role.clone();
        let notify = props.on_notify.clone();
        Callback::from(move |_| {
            let xml = build_drawio_xml(&tables_summary, &last_sql_text, &role);
            match trigger_download("diagrama_flujo_harold_teinor.drawio", &xml, "application/xml") {
                Ok(_) => notify.emit("Archivo .drawio descargado (listo para draw.io).".to_string()),
                Err(e) => notify.emit(format!("Error descargando .drawio: {e}")),
            }
        })
    };

    let on_download_svg = {
        let svg_markup = svg_markup.clone();
        let notify = props.on_notify.clone();
        Callback::from(move |_| {
            match trigger_download("diagrama_flujo_harold_teinor.svg", &svg_markup, "image/svg+xml") {
                Ok(_) => notify.emit("Imagen SVG descargada.".to_string()),
                Err(e) => notify.emit(format!("Error descargando SVG: {e}")),
            }
        })
    };

    let on_print_pdf = Callback::from(|_| {
        if let Some(w) = web_sys::window() {
            let _ = w.print();
        }
    });

    let on_open_diagrams_net = Callback::from(|_| {
        if let Some(w) = web_sys::window() {
            let _ = w.open_with_url_and_target("https://app.diagrams.net/", "_blank");
        }
    });

    let svg_node = Html::from_html_unchecked(AttrValue::from(svg_markup));

    html! {
        <div class="page-container">
            <div class="page-header">
                <div>
                    <div class="page-title-row">
                        <h1 class="page-title">{ "Diagrama de Flujo en Vivo" }</h1>
                        <span class="pill pill-ok">{ "Generado en Rust · SVG automático" }</span>
                    </div>
                    <p class="page-desc">
                        { "Visualiza al instante el recorrido completo de TEINOR (Usuario → Frontend WASM → Backend FastAPI → SQLite Medallion) con tus tablas reales y exporta a .drawio, SVG o PDF con un clic." }
                    </p>
                </div>
                <div class="row-gap">
                    <button class="btn btn-primary" onclick={on_download_drawio}>{ "⬇ Descargar .drawio" }</button>
                    <button class="btn" onclick={on_download_svg}>{ "⬇ Descargar SVG" }</button>
                    <button class="btn" onclick={on_print_pdf}>{ "🖨 Imprimir / PDF" }</button>
                    <button class="btn btn-soft" onclick={on_open_diagrams_net}>{ "↗ Abrir app.diagrams.net" }</button>
                </div>
            </div>

            <div class="card">
                <div class="card-header">
                    <span>{ "Arquitectura y Flujo de Consulta SQL (actualizado con tu catálogo real)" }</span>
                    { if let Some(q) = (*last_query).as_ref() {
                        html! { <span class="pill pill-brand mono">{ format!("Última SQL #{}: {:.2} ms", q.id, q.duration_ms) }</span> }
                    } else {
                        html! { <span class="pill pill-muted">{ "Sin consultas recientes" }</span> }
                    } }
                </div>
                <div class="card-body" style="padding: 12px; overflow-x: auto;">
                    { svg_node }
                </div>
            </div>

            { if !lineage.is_empty() {
                html! {
                    <div class="card">
                        <div class="card-header">
                            <span>{ format!("Flujo Medallion activo ({} pipelines)", lineage.len()) }</span>
                            <span class="pill pill-ok">{ "Linaje en vivo" }</span>
                        </div>
                        <div class="card-body" style="display: flex; flex-direction: column; gap: 8px;">
                            { for lineage.iter().map(|e| html! {
                                <div class="row-between" style="padding: 9px 12px; border: 1px solid var(--border); border-radius: 8px; background: var(--bg-subtle);">
                                    <div class="row-gap">
                                        <span class="pill pill-warn mono">{ &e.source }</span>
                                        <span>{ "━━▶" }</span>
                                        <span class="pill pill-brand">{ &e.pipeline_name }</span>
                                        <span>{ "━━▶" }</span>
                                        <span class="pill pill-ok mono">{ &e.target }</span>
                                    </div>
                                    <span class="kpi-hint">{ format!("{} filas ({})", e.last_row_count, e.status) }</span>
                                </div>
                            }) }
                        </div>
                    </div>
                }
            } else { html! {} } }
        </div>
    }
}
