"""Rendu du rapport : dashboard console et dashboard HTML autonome.

Le HTML ne dépend d'aucune ressource externe (CSS inline, pas de JavaScript) :
il peut être ouvert directement, archivé en CI ou envoyé par mail.
"""

from __future__ import annotations

import html
import json
import os
import sys
from datetime import datetime, timezone
from pathlib import Path

from .preview import build_motif_svg, color_for
from .scoring import Evaluation, ScoreCard, evaluation_to_dict

GREEN = "\033[32m"
YELLOW = "\033[33m"
ORANGE = "\033[38;5;208m"
RED = "\033[31m"
BOLD = "\033[1m"
DIM = "\033[2m"
RESET = "\033[0m"

BAR_FULL = "█"
BAR_EMPTY = "░"


def _color_enabled(forced: bool | None) -> bool:
    if forced is not None:
        return forced
    return sys.stdout.isatty() and os.environ.get("NO_COLOR") is None


def _paint(text: str, code: str, enabled: bool) -> str:
    return f"{code}{text}{RESET}" if enabled else text


def _fr_int(value: int | float) -> str:
    return f"{int(value):,}".replace(",", " ")


def _fr_float(value: float, digits: int = 1) -> str:
    return f"{value:.{digits}f}".replace(".", ",")


def _bar(value: int, width: int = 20) -> str:
    filled = max(0, min(width, round(value / 100.0 * width)))
    return BAR_FULL * filled + BAR_EMPTY * (width - filled)


def _duration(seconds: float) -> str:
    if seconds < 60:
        return f"{seconds:.0f} s"
    minutes = int(seconds // 60)
    rest = seconds - minutes * 60
    return f"{minutes} min {rest:02.0f} s"


def _thread_length(metrics) -> str:
    if metrics.thread_length_mm < 1000.0:
        return f"{metrics.thread_length_mm:.0f} mm"
    return f"{_fr_float(metrics.thread_length_m)} m"


def _format_timestamp(value: str) -> str:
    try:
        moment = datetime.fromisoformat(value.replace("Z", "+00:00"))
        if moment.tzinfo is not None:
            moment = moment.astimezone(timezone.utc)
        return moment.strftime("%d/%m/%Y %H:%M UTC")
    except ValueError:
        return value


def _underlay_summary(metrics) -> str:
    parts: list[str] = []
    if metrics.fill_cover_count:
        parts.append(f"fill {metrics.fill_underlay_ratio * 100:.0f} %")
    if metrics.satin_width_max_mm >= 5.0:
        parts.append(f"satin {metrics.satin_underlay_ratio * 100:.0f} %")
    return " · ".join(parts) if parts else "non requise"


def _underlay_ok(metrics) -> bool:
    if metrics.fill_cover_count and metrics.fill_underlay_ratio < 1.0:
        return False
    if metrics.satin_width_max_mm >= 5.0 and metrics.satin_underlay_ratio < 1.0:
        return False
    return True


def _short(text: str, limit: int = 220) -> str:
    text = " ".join(text.split())
    return text if len(text) <= limit else text[: limit - 1] + "…"


def score_tone(value: int) -> str:
    if value >= 85:
        return "good"
    if value >= 70:
        return "warn"
    if value >= 55:
        return "orange"
    return "bad"


def score_icon(value: int) -> str:
    tone = score_tone(value)
    return {"good": "✓", "warn": "!", "orange": "!", "bad": "✕"}[tone]


def verdict_tone(verdict: str) -> str:
    if verdict.startswith("PRÊT"):
        return "good"
    if verdict.startswith("À VÉRIFIER"):
        return "warn"
    if verdict.startswith("CORRECTIONS"):
        return "orange"
    return "bad"


def _ansi_tone(value: int) -> str:
    return {
        "good": GREEN,
        "warn": YELLOW,
        "orange": ORANGE,
        "bad": RED,
    }[score_tone(value)]


# ---------------------------------------------------------------------------
# Console
# ---------------------------------------------------------------------------
def render_console(evaluation: Evaluation, color: bool | None = None) -> str:
    """Rapport lisible dans un terminal, CI ou session OpenCode."""
    use_color = _color_enabled(color)
    m = evaluation.metrics
    line = "═" * 64
    thin = "─" * 64
    out: list[str] = []
    enabled = use_color

    out.append(line)
    out.append(_paint(f" RAPPORT DE TEST — {m.name}", BOLD, enabled))
    out.append(line)
    tone = verdict_tone(evaluation.verdict)
    tone_color = {"good": GREEN, "warn": YELLOW, "orange": ORANGE, "bad": RED}[tone]
    out.append(
        f" Verdict : {_paint(evaluation.verdict, BOLD + tone_color, enabled)}"
        f"   |   Score global : {_paint(f'{evaluation.global_score}/100 ({evaluation.grade})', BOLD, enabled)}"
    )
    if evaluation.global_score_note:
        out.append(f" {_paint(evaluation.global_score_note, DIM, enabled)}")
    applicable = [r for r in evaluation.rule_results if r.applicable]
    ignored = len(evaluation.rule_results) - len(applicable)
    controls = f" Contrôles : {sum(1 for r in applicable if r.ok)}/{len(applicable)} OK"
    if ignored:
        controls += f"  ·  {ignored} non applicable(s)"
    out.append(controls)
    out.append("")

    out.append(_paint(" INFORMATIONS DU MOTIF", BOLD, enabled))
    out.append(thin)
    out.append(f"   Taille              {_fr_float(m.width_mm)} × {_fr_float(m.height_mm)} mm")
    out.append(f"   Points              {_fr_int(m.stitch_count)}  (dont {_fr_int(m.real_stitch_count)} productifs)")
    out.append(
        f"   Satin / Fill / Run  {_fr_int(m.satin_count)} / {_fr_int(m.fill_count)} / {_fr_int(m.run_count)}"
    )
    out.append(f"   Couleurs            {m.color_count}  ({m.color_changes} changement(s), {m.sections} section(s))")
    out.append(
        f"   Sauts               {_fr_int(m.jump_count)}  "
        f"(total {_fr_float(m.jump_total_mm)} mm, max {_fr_float(m.jump_max_mm)} mm)"
    )
    out.append(f"   Coupes              {_fr_int(m.trim_count)}  ({_fr_float(m.trim_count_per_1000)} / 1000 points)")
    out.append(f"   Fil estimé          {_thread_length(m)}  (longueur × 1,4)")
    out.append(f"   Temps estimé        ~{_duration(m.estimated_time_s)}")
    out.append(f"   Densité             {_fr_float(m.density_per_cm2)} points/cm²")
    if evaluation.motif.metadata_complete:
        out.append(f"   Sous-couche         {_underlay_summary(m)}")
    else:
        out.append("   Sous-couche         non évaluée (fichier importé)")
    out.append("")

    out.append(_paint(" COULEURS", BOLD, enabled))
    out.append(thin)
    for color in m.colors:
        out.append(
            f"   {color.label:<8} index {color.color_index:<3} "
            f"{_fr_int(color.stitch_count):>6} pts · {_fr_int(color.length_mm)} mm · "
            f"{color.sections} section(s)"
        )
    out.append("")

    out.append(_paint(" SCORES", BOLD, enabled))
    out.append(thin)
    for score in evaluation.scores:
        color_code = _ansi_tone(score.value)
        out.append(
            f"   {score.label:<26} {_paint(_bar(score.value), color_code, enabled)} "
            f"{score.value:>3}/100  {score.grade}  ({int(score.weight * 100)} %)"
        )
        for detail in score.details[:3]:
            out.append(f"      {_paint(detail, DIM, enabled)}")
    out.append("")

    out.append(_paint(" CONTRÔLES MACHINE", BOLD, enabled))
    out.append(thin)
    for result in evaluation.rule_results:
        if not result.applicable:
            badge = _paint("[N/A]", YELLOW, enabled)
        elif result.ok:
            badge = _paint("[OK]", GREEN, enabled)
        else:
            badge = _paint("[KO]", RED, enabled)
        out.append(f"   {badge} {result.test_id} — {result.label}")
        if not result.ok and result.signal is not None:
            out.append(f"        Observé : {_short(result.signal.observed, 160)}")
            out.append(f"        Seuil   : {_short(result.signal.threshold, 120)}")
    out.append("")

    out.append(_paint(" POINTS À SURVEILLER", BOLD, enabled))
    out.append(thin)
    if evaluation.issues:
        for issue in evaluation.issues:
            color_code = RED if issue.severity == "critique" else ORANGE if issue.severity == "majeur" else YELLOW
            out.append(f"   {_paint(f'[{issue.severity.upper()}]', color_code, enabled)} {issue.title}")
            out.append(f"      {_short(issue.detail, 180)}")
            out.append(f"      → {_short(issue.recommendation, 180)}")
    else:
        out.append(f"   {_paint('✓ Aucun point bloquant détecté.', GREEN, enabled)}")
    out.append("")

    out.append(_paint(" RÉPARTITION DES POINTS", BOLD, enabled))
    out.append(thin)
    composition = (
        ("Satin", m.satin_count),
        ("Fill", m.fill_count),
        ("Run", m.run_count),
        ("Zigzag", m.zigzag_count),
        ("Saut", m.jump_count),
        ("Coupe", m.trim_count),
    )
    total = max(1, m.stitch_count)
    for label, count in composition:
        if not count:
            continue
        pct = count / total * 100.0
        out.append(f"   {label:<8} {_bar(round(pct), 24)} {_fr_int(count):>7}  ({_fr_float(pct)} %)")
    out.append("")
    out.append(_paint(" Note : le temps estimé suppose 1 050 pts/min, 20 s par changement de couleur et 4 s par coupe.", DIM, enabled))
    out.append(" Le fil est estimé à 1,4 × la longueur de point productive.")
    out.append(_paint(" Aperçu visuel : --format html (dashboard) ou --format svg (fichier).", DIM, enabled))
    return "\n".join(out)


# ---------------------------------------------------------------------------
# JSON
# ---------------------------------------------------------------------------
def render_json(evaluation: Evaluation) -> str:
    return json.dumps(evaluation_to_dict(evaluation), ensure_ascii=False, indent=2)


# ---------------------------------------------------------------------------
# HTML
# ---------------------------------------------------------------------------
def _h(value: object) -> str:
    return html.escape(str(value), quote=True)


def _html_gauge(score: ScoreCard) -> str:
    tone = score_tone(score.value)
    circumference = 326.7
    dash = score.value / 100.0 * circumference
    return f"""
    <article class="score-card tone-{tone}">
      <div class="gauge">
        <svg viewBox="0 0 120 120" role="img" aria-label="{_h(score.label)} : {score.value} sur 100">
          <circle class="gauge-bg" cx="60" cy="60" r="52"></circle>
          <circle class="gauge-fg" cx="60" cy="60" r="52"
                  stroke-dasharray="{dash:.1f} {circumference:.1f}"
                  transform="rotate(-90 60 60)"></circle>
          <text class="gauge-value" x="60" y="64" text-anchor="middle">{score.value}</text>
          <text class="gauge-unit" x="60" y="82" text-anchor="middle">/100</text>
        </svg>
      </div>
      <h3>{_h(score.label)}</h3>
      <p class="score-meta">Note <strong>{score.grade}</strong> · poids {int(score.weight * 100)} %</p>
      <details>
        <summary>Détail des points ({len(score.details)})</summary>
        <ul>{''.join(f'<li>{_h(detail)}</li>' for detail in score.details)}</ul>
      </details>
    </article>
    """


def _html_rule_rows(evaluation: Evaluation) -> str:
    rows: list[str] = []
    for result in evaluation.rule_results:
        if not result.applicable:
            status = '<span class="badge badge-na">— N/A</span>'
            reason = result.signal.detail if result.signal is not None else ""
            observation = f'<span class="muted">{_h(reason)}</span>'
        elif result.ok:
            status = '<span class="badge badge-ok">✓ OK</span>'
            observation = '<span class="muted">Conforme</span>'
        else:
            status = '<span class="badge badge-ko">✕ KO</span>'
            signal = result.signal
            observed = _short(signal.observed, 260) if signal else ""
            threshold = _short(signal.threshold, 160) if signal else ""
            observation = (
                f"<strong>{_h(observed)}</strong>"
                f"<br><span class=\"muted\">Seuil : {_h(threshold)}</span>"
            )
        rows.append(
            f"<tr><td><strong>{_h(result.test_id)}</strong><br>{_h(result.label)}</td>"
            f"<td>{status}</td><td>{observation}</td></tr>"
        )
    return "".join(rows)


def _html_issues(evaluation: Evaluation) -> str:
    if not evaluation.issues:
        return '<div class="empty-ok"><span>✓</span><div><strong>Aucun point bloquant</strong><br>Le motif respecte les contrôles actuels.</div></div>'
    blocks: list[str] = []
    for issue in evaluation.issues:
        severity = issue.severity
        blocks.append(
            f"""
            <article class="issue issue-{severity}">
              <div class="issue-head">
                <span class="sev sev-{severity}">{_h(severity.upper())}</span>
                <strong>{_h(issue.title)}</strong>
              </div>
              <p>{_h(issue.detail)}</p>
              <p class="recommendation">→ {_h(issue.recommendation)}</p>
            </article>
            """
        )
    return "".join(blocks)


def _html_composition(evaluation: Evaluation) -> str:
    m = evaluation.metrics
    parts = (
        ("Satin", m.satin_count, "satin"),
        ("Fill", m.fill_count, "fill"),
        ("Run", m.run_count, "run"),
        ("Zigzag", m.zigzag_count, "zigzag"),
        ("Saut", m.jump_count, "jump"),
        ("Coupe", m.trim_count, "trim"),
    )
    total = max(1, m.stitch_count)
    blocks: list[str] = []
    for label, count, css in parts:
        if not count:
            continue
        pct = count / total * 100.0
        blocks.append(
            f"""
            <div class="comp-row">
              <span class="comp-label">{_h(label)}</span>
              <div class="comp-track"><div class="comp-fill {css}" style="width:{pct:.2f}%"></div></div>
              <span class="comp-value">{_fr_int(count)} <span class="muted">({_fr_float(pct)} %)</span></span>
            </div>
            """
        )
    return "".join(blocks)


def _html_colors(evaluation: Evaluation) -> str:
    rows: list[str] = []
    for color in evaluation.metrics.colors:
        dot = color_for(color.color_index)
        rows.append(
            f"""
            <tr>
              <td><span class="color-dot" style="background:{dot}"></span> <strong>{_h(color.label)}</strong><br><span class="muted color-index">index {color.color_index}</span></td>
              <td class="num">{_fr_int(color.stitch_count)}</td>
              <td class="num">{_fr_float(color.length_mm / 10.0, 1)} cm</td>
              <td class="num">{_fr_int(color.sections)}</td>
              <td>{_fr_int(color.jump_count)} sauts · {_fr_int(color.trim_count)} coupes</td>
            </tr>
            """
        )
    return "".join(rows)


def _html_kpis(evaluation: Evaluation) -> str:
    m = evaluation.metrics
    size_tone = "good" if m.width_mm <= 360.0 and m.height_mm <= 350.0 else "bad"
    if evaluation.motif.metadata_complete:
        underlay = (
            "Sous-couche",
            "Conforme" if _underlay_ok(m) else "À revoir",
            _underlay_summary(m),
            "good" if _underlay_ok(m) else "warn",
        )
    else:
        underlay = ("Sous-couche", "Non évaluée", "fichier importé", "neutral")
    kpis = (
        ("Points", _fr_int(m.stitch_count), f"dont {_fr_int(m.real_stitch_count)} productifs", "neutral"),
        ("Couleurs", _fr_int(m.color_count), f"{m.color_changes} changement(s)", "neutral"),
        ("Sauts", _fr_int(m.jump_count), f"max {_fr_float(m.jump_max_mm)} mm", "warn" if m.long_jump_count else "good"),
        ("Coupes", _fr_int(m.trim_count), f"{_fr_float(m.trim_count_per_1000)} / 1000 pts", "warn" if m.trim_count > 10 else "good"),
        ("Dimensions", f"{_fr_float(m.width_mm)} × {_fr_float(m.height_mm)} mm", "zone Pfaff 360 × 350 mm", size_tone),
        ("Temps estimé", f"~{_duration(m.estimated_time_s)}", "à 1 050 pts/min", "neutral"),
        ("Fil estimé", _thread_length(m), "longueur × 1,4", "neutral"),
        ("Densité", f"{_fr_float(m.density_per_cm2)} pts/cm²", "boîte englobante", "neutral"),
        underlay,
    )
    return "".join(
        f"""
        <article class="kpi kpi-{tone}">
          <span class="kpi-label">{_h(label)}</span>
          <strong class="kpi-value">{_h(value)}</strong>
          <span class="kpi-note">{_h(note)}</span>
        </article>
        """
        for label, value, note, tone in kpis
    )


def _html_preview(evaluation: Evaluation) -> str:
    return build_motif_svg(evaluation.motif, width=820, max_height=560)


def _html_preview_legend(evaluation: Evaluation) -> str:
    m = evaluation.metrics
    items: list[str] = []
    for color in m.colors:
        items.append(
            f'<span class="legend-item"><span class="legend-dot" '
            f'style="background:{color_for(color.color_index)}"></span>'
            f"{_h(color.label)} <span class=\"muted\">{_fr_int(color.stitch_count)} pts</span></span>"
        )
    if m.underlay_stitch_count:
        items.append(
            '<span class="legend-item"><span class="legend-line legend-underlay"></span>'
            "Sous-couche</span>"
        )
    if m.jump_count:
        items.append(
            '<span class="legend-item"><span class="legend-line legend-jump"></span>'
            "Saut</span>"
        )
    if m.critical_jump_count:
        items.append(
            '<span class="legend-item"><span class="legend-line legend-critical"></span>'
            "Saut critique (≥ 12,1 mm)</span>"
        )
    if m.trim_count:
        items.append(
            '<span class="legend-item"><span class="legend-cross">×</span>Coupe</span>'
        )
    items.append(
        '<span class="legend-item"><span class="legend-dot" style="background:#16a34a"></span>Départ</span>'
    )
    items.append(
        '<span class="legend-item"><span class="legend-dot" style="background:#0f172a"></span>Fin</span>'
    )
    return "".join(items)


def render_html(evaluation: Evaluation) -> str:
    """Dashboard HTML autonome, en français, imprimable."""
    m = evaluation.metrics
    tone = verdict_tone(evaluation.verdict)
    icon = {"good": "✓", "warn": "!", "orange": "!", "bad": "✕"}[tone]
    score_cards = "".join(_html_gauge(score) for score in evaluation.scores)
    applicable_rules = [r for r in evaluation.rule_results if r.applicable]
    rules_count = sum(1 for r in applicable_rules if r.ok)
    total_rules = len(applicable_rules)
    ignored_rules = len(evaluation.rule_results) - total_rules

    return f"""<!DOCTYPE html>
<html lang="fr">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Rapport broderie — {_h(m.name)}</title>
<style>
  :root {{
    --bg: #f1f5f9;
    --card: #ffffff;
    --ink: #0f172a;
    --muted: #64748b;
    --line: #e2e8f0;
    --good: #15803d;
    --good-bg: #dcfce7;
    --warn: #a16207;
    --warn-bg: #fef9c3;
    --orange: #c2410c;
    --orange-bg: #ffedd5;
    --bad: #b91c1c;
    --bad-bg: #fee2e2;
    --accent: #1d4ed8;
    --shadow: 0 10px 30px rgba(15, 23, 42, .08);
  }}
  * {{ box-sizing: border-box; }}
  body {{
    margin: 0; background: var(--bg); color: var(--ink);
    font-family: "Segoe UI", system-ui, -apple-system, Arial, sans-serif;
    line-height: 1.45;
  }}
  .wrap {{ max-width: 1180px; margin: 0 auto; padding: 28px 20px 48px; }}
  .hero {{
    background: linear-gradient(135deg, #0f172a 0%, #1e3a5f 62%, #1d4ed8 100%);
    color: #fff; border-radius: 22px; padding: 28px 30px;
    display: flex; justify-content: space-between; gap: 24px; align-items: center;
    box-shadow: var(--shadow);
  }}
  .eyebrow {{ margin: 0 0 6px; text-transform: uppercase; letter-spacing: .14em; font-size: 12px; opacity: .75; }}
  .hero h1 {{ margin: 0 0 6px; font-size: clamp(26px, 4vw, 40px); line-height: 1.08; }}
  .hero .meta {{ margin: 0; opacity: .78; font-size: 13px; }}
  .verdict-box {{
    display: flex; align-items: center; gap: 14px; min-width: 260px;
    background: rgba(255,255,255,.12); border: 1px solid rgba(255,255,255,.24);
    border-radius: 16px; padding: 16px 18px;
  }}
  .verdict-icon {{
    width: 46px; height: 46px; border-radius: 50%; display: grid; place-items: center;
    font-size: 25px; font-weight: 800; flex: 0 0 auto;
  }}
  .verdict-good .verdict-icon {{ background: #22c55e; color: #052e16; }}
  .verdict-warn .verdict-icon {{ background: #facc15; color: #422006; }}
  .verdict-orange .verdict-icon {{ background: #fb923c; color: #431407; }}
  .verdict-bad .verdict-icon {{ background: #ef4444; color: #450a0a; }}
  .verdict-box strong {{ display: block; font-size: 19px; }}
  .verdict-box small {{ opacity: .82; }}
  .verdict-box .score-note {{ display: block; margin-top: 4px; opacity: .72; font-size: 11px; }}
  .section-title {{ display: flex; align-items: baseline; gap: 12px; margin: 30px 0 12px; }}
  .section-title h2 {{ margin: 0; font-size: 20px; }}
  .section-title span {{ color: var(--muted); font-size: 13px; }}
  .kpis {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 12px; }}
  .kpi {{
    background: var(--card); border: 1px solid var(--line); border-radius: 16px;
    padding: 14px 16px; box-shadow: 0 4px 14px rgba(15,23,42,.04);
    border-top: 4px solid #cbd5e1;
  }}
  .kpi-good {{ border-top-color: var(--good); }}
  .kpi-warn {{ border-top-color: #eab308; }}
  .kpi-bad {{ border-top-color: var(--bad); }}
  .kpi-label {{ display: block; color: var(--muted); font-size: 12px; text-transform: uppercase; letter-spacing: .07em; }}
  .kpi-value {{ display: block; font-size: clamp(18px, 1.5vw, 23px); line-height: 1.15; margin: 4px 0 2px; letter-spacing: -.02em; overflow-wrap: anywhere; }}
  .kpi-note {{ display: block; color: var(--muted); font-size: 12px; }}
  .preview-panel {{ padding: 16px 16px 12px; }}
  .preview-canvas {{ background: #fbfdff; border: 1px solid var(--line); border-radius: 14px; overflow: hidden; }}
  .preview-canvas svg {{ display: block; width: 100%; height: auto; }}
  .preview-legend {{ display: flex; flex-wrap: wrap; gap: 10px 18px; margin-top: 12px; font-size: 12px; color: var(--muted); }}
  .legend-item {{ display: inline-flex; align-items: center; gap: 6px; }}
  .legend-dot {{ width: 9px; height: 9px; border-radius: 50%; display: inline-block; }}
  .legend-line {{ width: 22px; height: 0; border-top-width: 3px; border-top-style: solid; display: inline-block; }}
  .legend-underlay {{ border-top-color: #94a3b8; opacity: .55; }}
  .legend-jump {{ border-top-color: #f59e0b; border-top-style: dashed; }}
  .legend-critical {{ border-top-color: #dc2626; border-top-style: dashed; }}
  .legend-cross {{ color: #b91c1c; font-weight: 800; line-height: 1; }}
  .preview-note {{ margin: 10px 2px 0; color: var(--muted); font-size: 12px; }}
  .scores {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 14px; }}
  .score-card {{
    background: var(--card); border: 1px solid var(--line); border-radius: 18px;
    padding: 18px; box-shadow: var(--shadow);
  }}
  .score-card h3 {{ margin: 10px 0 4px; font-size: 16px; }}
  .score-meta {{ margin: 0 0 10px; color: var(--muted); font-size: 13px; }}
  .gauge svg {{ width: 130px; height: 130px; display: block; margin: 0 auto; }}
  .gauge-bg {{ fill: none; stroke: #e2e8f0; stroke-width: 12; }}
  .gauge-fg {{ fill: none; stroke-width: 12; stroke-linecap: round; transition: stroke-dasharray .3s ease; }}
  .tone-good .gauge-fg {{ stroke: #16a34a; }}
  .tone-warn .gauge-fg {{ stroke: #eab308; }}
  .tone-orange .gauge-fg {{ stroke: #f97316; }}
  .tone-bad .gauge-fg {{ stroke: #ef4444; }}
  .gauge-value {{ font-size: 28px; font-weight: 800; fill: var(--ink); }}
  .gauge-unit {{ font-size: 11px; fill: var(--muted); }}
  details {{ border-top: 1px dashed var(--line); padding-top: 8px; }}
  summary {{ cursor: pointer; color: var(--accent); font-size: 12px; }}
  details ul {{ margin: 8px 0 0 18px; padding: 0; color: var(--muted); font-size: 12px; }}
  details li {{ margin: 4px 0; }}
  .panels {{ display: grid; grid-template-columns: 1.35fr 1fr; gap: 16px; align-items: start; }}
  .panel {{ background: var(--card); border: 1px solid var(--line); border-radius: 18px; padding: 20px; box-shadow: var(--shadow); }}
  .panel h3 {{ margin: 0 0 12px; font-size: 17px; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 13px; }}
  th {{ text-align: left; color: var(--muted); font-size: 11px; text-transform: uppercase; letter-spacing: .06em; padding: 8px 10px; border-bottom: 1px solid var(--line); }}
  td {{ padding: 10px; border-bottom: 1px solid #f1f5f9; vertical-align: top; }}
  tr:last-child td {{ border-bottom: 0; }}
  .num {{ text-align: right; font-variant-numeric: tabular-nums; }}
  .muted {{ color: var(--muted); }}
  .badge {{ display: inline-block; padding: 3px 9px; border-radius: 999px; font-size: 11px; font-weight: 700; white-space: nowrap; }}
  .badge-ok {{ background: var(--good-bg); color: var(--good); }}
  .badge-ko {{ background: var(--bad-bg); color: var(--bad); }}
  .badge-na {{ background: var(--warn-bg); color: var(--warn); }}
  .issue {{ border: 1px solid var(--line); border-left: 5px solid #cbd5e1; border-radius: 12px; padding: 12px 14px; margin-bottom: 10px; background: #fbfdff; }}
  .issue-critique {{ border-left-color: var(--bad); background: #fff7f7; }}
  .issue-majeur {{ border-left-color: var(--orange); background: #fffaf5; }}
  .issue-mineur {{ border-left-color: #eab308; background: #fffdf3; }}
  .issue-head {{ display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }}
  .issue p {{ margin: 7px 0 0; font-size: 13px; color: #334155; }}
  .recommendation {{ color: var(--accent) !important; font-weight: 600; }}
  .sev {{ font-size: 10px; font-weight: 800; letter-spacing: .08em; padding: 2px 7px; border-radius: 999px; }}
  .sev-critique {{ background: var(--bad-bg); color: var(--bad); }}
  .sev-majeur {{ background: var(--orange-bg); color: var(--orange); }}
  .sev-mineur {{ background: var(--warn-bg); color: var(--warn); }}
  .empty-ok {{ display: flex; gap: 12px; align-items: center; background: var(--good-bg); color: #14532d; border-radius: 14px; padding: 16px; }}
  .empty-ok span {{ font-size: 26px; }}
  .comp-row {{ display: grid; grid-template-columns: 70px 1fr 120px; align-items: center; gap: 10px; margin: 9px 0; font-size: 13px; }}
  .comp-track {{ height: 12px; background: #eef2f7; border-radius: 999px; overflow: hidden; }}
  .comp-fill {{ height: 100%; border-radius: 999px; background: #64748b; }}
  .comp-fill.satin {{ background: #2563eb; }}
  .comp-fill.fill {{ background: #7c3aed; }}
  .comp-fill.run {{ background: #0891b2; }}
  .comp-fill.zigzag {{ background: #db2777; }}
  .comp-fill.jump {{ background: #f59e0b; }}
  .comp-fill.trim {{ background: #ef4444; }}
  .comp-value {{ text-align: right; font-variant-numeric: tabular-nums; }}
  .color-dot {{ display: inline-block; width: 10px; height: 10px; border-radius: 50%; margin-right: 5px; vertical-align: middle; }}
  .color-index {{ white-space: nowrap; font-size: 11px; }}
  .assumptions {{ color: var(--muted); font-size: 12px; }}
  .assumptions ul {{ margin: 8px 0 0 18px; padding: 0; }}
  .footer {{ margin-top: 26px; color: var(--muted); font-size: 12px; text-align: center; }}
  @media (max-width: 820px) {{
    .hero {{ flex-direction: column; align-items: flex-start; }}
    .panels {{ grid-template-columns: 1fr; }}
    .verdict-box {{ width: 100%; }}
    .comp-row {{ grid-template-columns: 60px 1fr 95px; }}
  }}
  @media print {{
    body {{ background: #fff; }}
    .wrap {{ max-width: none; padding: 0; }}
    .hero, .panel, .kpi, .score-card {{ box-shadow: none; }}
    .score-card, .panel, .kpi {{ break-inside: avoid; }}
  }}
</style>
</head>
<body>
<main class="wrap">
  <header class="hero">
    <div>
      <p class="eyebrow">Rapport de test broderie</p>
      <h1>{_h(m.name)}</h1>
      <p class="meta">{_fr_float(m.width_mm)} × {_fr_float(m.height_mm)} mm · {_fr_int(m.stitch_count)} points · généré le <time datetime="{_h(evaluation.generated_at)}">{_h(_format_timestamp(evaluation.generated_at))}</time></p>
    </div>
    <div class="verdict-box verdict-{tone}">
      <span class="verdict-icon">{icon}</span>
      <div>
        <strong>{_h(evaluation.verdict)}</strong>
        <small>Score global {evaluation.global_score}/100 · note {evaluation.grade} · {rules_count}/{total_rules} contrôles OK{(' · ' + str(ignored_rules) + ' N/A') if ignored_rules else ''}</small>
        {f'<small class="score-note">{_h(evaluation.global_score_note)}</small>' if evaluation.global_score_note else ''}
      </div>
    </div>
  </header>

  <div class="section-title"><h2>Indicateurs clés</h2><span>lecture immédiate</span></div>
  <section class="kpis">{_html_kpis(evaluation)}</section>

  <div class="section-title"><h2>Aperçu du motif</h2><span>points réels · sauts en pointillés</span></div>
  <section class="panel preview-panel">
    <div class="preview-canvas">{_html_preview(evaluation)}</div>
    <div class="preview-legend">{_html_preview_legend(evaluation)}</div>
    <p class="preview-note">Trait plein : point productif · trait clair : sous-couche · pointillés : saut · croix : coupe. La barre en bas indique l'échelle.</p>
  </section>

  <div class="section-title"><h2>Scores</h2><span>0 = risque maximal · 100 = idéal</span></div>
  <section class="scores">{score_cards}</section>

  <div class="section-title"><h2>Contrôles machine et points à surveiller</h2><span>règles T1–T11 + synthèse</span></div>
  <section class="panels">
    <div class="panel">
      <h3>Contrôles Pfaff / moteur</h3>
      <table>
        <thead><tr><th>Contrôle</th><th>Statut</th><th>Observation</th></tr></thead>
        <tbody>{_html_rule_rows(evaluation)}</tbody>
      </table>
    </div>
    <div class="panel">
      <h3>Points à surveiller</h3>
      {_html_issues(evaluation)}
    </div>
  </section>

  <div class="section-title"><h2>Composition et couleurs</h2><span>répartition des points</span></div>
  <section class="panels">
    <div class="panel">
      <h3>Répartition des points</h3>
      {_html_composition(evaluation)}
    </div>
    <div class="panel">
      <h3>Fils / couleurs</h3>
      <table>
        <thead><tr><th>Fil</th><th class="num">Points</th><th class="num">Longueur</th><th class="num">Sections</th><th>Mouvements</th></tr></thead>
        <tbody>{_html_colors(evaluation)}</tbody>
      </table>
    </div>
  </section>

  <div class="section-title"><h2>Hypothèses de calcul</h2><span>transparence</span></div>
  <section class="panel assumptions">
    <ul>
      <li>Temps estimé : 1 050 points/min, +20 s par changement de couleur, +4 s par coupe.</li>
      <li>Fil estimé : longueur de point productive × 1,4 (ratio fil/point standard).</li>
      <li>Densité : points productifs / surface de la boîte englobante ; peut surestimer les zones vides.</li>
      <li>Limites Pfaff 750 : zone 360 × 350 mm, longueur de point ≤ 6 mm, largeur satin conseillée 0,8–5 mm.</li>
      <li>Sauts : &gt; 2 mm = saut explicite attendu ; ≥ 12,1 mm = saut machine critique.</li>
    </ul>
  </section>

  <p class="footer">Rapport généré par le dispositif de test du projet broderie · format autonome, aucune ressource externe.</p>
</main>
</body>
</html>
"""


def write_report(path: str | Path, content: str) -> Path:
    """Écrit un rapport UTF-8 et renvoie le chemin résolu."""
    target = Path(path)
    if target.is_dir():
        raise IsADirectoryError(f"le chemin de rapport est un dossier : {target}")
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(content, encoding="utf-8")
    return target
