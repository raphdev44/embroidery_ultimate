import { useCallback, useEffect, useRef, useState } from "react";

import {
  composeMotif,
  correct,
  download,
  editMotif,
  exportMotif,
  fetchDemo,
  fetchEngines,
  fetchPresets,
  generate,
  optimize,
} from "./api";
import { addElement, createMotifElement, nextColorIndex } from "./composition";
import ArtworkSection, { type ArtworkState } from "./sections/ArtworkSection";
import ComposeSection from "./sections/ComposeSection";
import ContextRail from "./sections/ContextRail";
import EditSection from "./sections/EditSection";
import ExportSection from "./sections/ExportSection";
import GenerateSection from "./sections/GenerateSection";
import SettingsDialog from "./sections/SettingsDialog";
import PatternSection from "./sections/PatternSection";
import PreviewSection from "./sections/PreviewSection";
import QualitySection from "./sections/QualitySection";
import { INITIAL_SIMULATION, type SimulationState } from "./simulation";
import {
  BITMAP_SETTINGS_DEFAULTS,
  DEFAULT_HOOP,
  availableFormats,
  canGenerateArtwork,
  hoopFromMachine,
  loadEngine,
  loadPreviewMode,
  optimizeSummary,
  productionSheetHtml,
  saveEngine,
  savePreviewMode,
  togglePreviewMode,
  type BitmapSettings,
  type PreviewMode,
} from "./state";
import type {
  ComposeElement,
  EditOperation,
  EnginesPayload,
  ExportFormat,
  MotifPayload,
  Presets,
  RuleResult,
} from "./types";

type Mode = "digitaliser" | "editer" | "composer" | "verifier" | "exporter";

const MODES: {
  id: Mode;
  label: string;
  index: string;
  hint: string;
}[] = [
  {
    id: "digitaliser",
    label: "Digitaliser",
    index: "01",
    hint: "Importer un SVG ou une image, choisir le cadre et générer un plan de broderie.",
  },
  {
    id: "editer",
    label: "Éditer",
    index: "02",
    hint: "Déplacer, tourner et mettre à l'échelle le motif courant.",
  },
  {
    id: "composer",
    label: "Composer",
    index: "03",
    hint: "Assembler formes, lettrages et motifs dans un même plan.",
  },
  {
    id: "verifier",
    label: "Contrôler",
    index: "04",
    hint: "Passer les onze règles qualité et corriger les points à risque.",
  },
  {
    id: "exporter",
    label: "Exporter",
    index: "05",
    hint: "Simuler, vérifier puis produire les fichiers DST et PES.",
  },
];

function mm(value: number): string {
  return `${value.toFixed(1).replace(".", ",")} mm`;
}

/** Stockage local, tolérant aux contextes où il est inaccessible. */
function modeStorage(): Storage | null {
  try {
    return window.localStorage;
  } catch {
    return null;
  }
}

export default function App() {
  const [mode, setMode] = useState<Mode>("digitaliser");
  const [contextOpen, setContextOpen] = useState(() => window.innerWidth > 1180);
  const [navOpen, setNavOpen] = useState(false);
  const [presets, setPresets] = useState<Presets | null>(null);
  const [presetsError, setPresetsError] = useState<string | null>(null);
  const [globalError, setGlobalError] = useState<string | null>(null);
  const [machineId, setMachineId] = useState("");
  const [fabricId, setFabricId] = useState("");
  const [motifName, setMotifName] = useState("Mon motif");

  const [artwork, setArtwork] = useState<ArtworkState | null>(null);
  const [artworkError, setArtworkError] = useState<string | null>(null);
  const [bitmapSettings, setBitmapSettings] = useState<BitmapSettings>(BITMAP_SETTINGS_DEFAULTS);
  const artworkUrl = useRef<string | null>(null);

  const [payload, setPayload] = useState<MotifPayload | null>(null);
  const payloadRef = useRef<MotifPayload | null>(null);
  const motifNameRef = useRef("Mon motif");

  const [elements, setElements] = useState<ComposeElement[]>([]);
  const [composed, setComposed] = useState<MotifPayload | null>(null);
  const [composing, setComposing] = useState(false);
  const [composeError, setComposeError] = useState<string | null>(null);
  const composeSeq = useRef(0);

  const [editing, setEditing] = useState(false);
  const [editMessage, setEditMessage] = useState<string | null>(null);
  const [editError, setEditError] = useState<string | null>(null);

  const [loading, setLoading] = useState(false);
  const [correcting, setCorrecting] = useState(false);
  const [optimizing, setOptimizing] = useState(false);
  const [optimizeMessage, setOptimizeMessage] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const [generateError, setGenerateError] = useState<string | null>(null);
  const [generateInfo, setGenerateInfo] = useState<string | null>(null);
  const [exportMessage, setExportMessage] = useState<string | null>(null);
  const [exportError, setExportError] = useState<string | null>(null);
  const [exportFormat, setExportFormat] = useState<ExportFormat>("dst");
  const [highlight, setHighlight] = useState<number[]>([]);
  const [warnings, setWarnings] = useState<string[]>([]);
  const [simulation, setSimulation] = useState<SimulationState>(INITIAL_SIMULATION);
  // Mode d'aperçu global : une seule source de vérité pour tous les écrans.
  const [previewMode, setPreviewMode] = useState<PreviewMode>(() =>
    loadPreviewMode(modeStorage()),
  );
  const [engines, setEngines] = useState<EnginesPayload | null>(null);
  const [enginesError, setEnginesError] = useState<string | null>(null);
  const [engineId, setEngineId] = useState<string>(() => loadEngine(modeStorage()) ?? "");
  const [settingsOpen, setSettingsOpen] = useState(false);

  useEffect(() => {
    fetchPresets()
      .then((data) => {
        setPresets(data);
        const defaultMachine =
          data.machines.find((machine) => machine.id === data.default_machine_id) ??
          data.machines[0];
        setMachineId(defaultMachine?.id ?? "");
        setFabricId(data.default_fabric_id);
      })
      .catch((error: unknown) => {
        setPresetsError(
          error instanceof Error ? error.message : "Impossible de charger les presets.",
        );
      });
  }, []);

  useEffect(() => {
    return () => {
      if (artworkUrl.current) URL.revokeObjectURL(artworkUrl.current);
    };
  }, []);

  useEffect(() => {
    payloadRef.current = payload;
  }, [payload]);

  useEffect(() => {
    savePreviewMode(previewMode, modeStorage());
  }, [previewMode]);

  useEffect(() => {
    fetchEngines()
      .then((data) => {
        setEngines(data);
        setEnginesError(null);
        setEngineId((current) =>
          data.engines.some((engine) => engine.id === current)
            ? current
            : data.default_id,
        );
      })
      .catch((error: unknown) => {
        setEnginesError(
          error instanceof Error
            ? error.message
            : "Impossible de charger les moteurs de numérisation.",
        );
      });
  }, []);

  useEffect(() => {
    if (engineId) saveEngine(engineId, modeStorage());
  }, [engineId]);

  const applyPayload = useCallback((next: MotifPayload) => {
    payloadRef.current = next;
    // Le cadre et le tissu affichés suivent toujours le payload évalué par l'API.
    setMachineId(next.machine.id);
    setFabricId(next.fabric.id);
    motifNameRef.current = next.motif.name;
    setMotifName(next.motif.name);
    setPayload(next);
    setHighlight([]);
    setWarnings(next.warnings);
    setSimulation({ ...INITIAL_SIMULATION });
    setOptimizeMessage(null);
    setEditMessage(null);
    setEditError(null);
    const formats = availableFormats(next);
    setExportFormat(formats[0] ?? "dst");
  }, []);

  const handlePreviewMode = useCallback((next: PreviewMode) => {
    setPreviewMode(next);
  }, []);

  const handleName = useCallback((value: string) => {
    setMotifName(value);
    motifNameRef.current = value;
    setPayload((current) =>
      current ? { ...current, motif: { ...current.motif, name: value } } : current,
    );
  }, []);

  const handleFile = useCallback((file: File) => {
    const isSvg = file.type === "image/svg+xml" || /\.svg$/i.test(file.name);
    const isImage = /^image\/(png|jpeg)$/.test(file.type) || /\.(png|jpe?g)$/i.test(file.name);
    if (!isSvg && !isImage) {
      setArtworkError(
        "Format non pris en charge : choisissez un SVG, un PNG ou un JPEG.",
      );
      return;
    }
    if (artworkUrl.current) URL.revokeObjectURL(artworkUrl.current);
    const url = URL.createObjectURL(file);
    artworkUrl.current = url;
    setArtwork({ file, previewUrl: url, kind: isSvg ? "svg" : "image" });
    setArtworkError(null);
    setGenerateInfo(null);
    setGenerateError(null);
  }, []);

  const handleClearArtwork = useCallback(() => {
    if (artworkUrl.current) URL.revokeObjectURL(artworkUrl.current);
    artworkUrl.current = null;
    setArtwork(null);
    setArtworkError(null);
  }, []);

  const handleGenerate = useCallback(async () => {
    if (!artwork) {
      setGenerateError("Chargez d'abord un artwork.");
      return;
    }
    setLoading(true);
    setGenerateError(null);
    setGenerateInfo(null);
    setExportMessage(null);
    setExportError(null);
    try {
      const data = await generate(
        artwork.file,
        machineId,
        fabricId,
        bitmapSettings,
        engineId,
      );
      applyPayload(data);
      setGenerateInfo(
        `Motif généré : ${data.indicators.total_points} points, ${data.indicators.color_count} couleur(s).`,
      );
    } catch (error) {
      setGenerateError(
        error instanceof Error ? error.message : "La génération a échoué, réessayez.",
      );
    } finally {
      setLoading(false);
    }
  }, [applyPayload, artwork, bitmapSettings, engineId, fabricId, machineId]);

  const handleDemo = useCallback(async () => {
    setLoading(true);
    setGenerateError(null);
    setGenerateInfo(null);
    try {
      const data = await fetchDemo();
      applyPayload(data);
      setGenerateInfo(
        `Motif de démonstration chargé : ${data.indicators.total_points} points.`,
      );
    } catch (error) {
      setGenerateError(
        error instanceof Error ? error.message : "Le motif de démonstration est indisponible.",
      );
    } finally {
      setLoading(false);
    }
  }, [applyPayload]);

  const handleCorrect = useCallback(
    async (rule: RuleResult) => {
      if (!payload) return;
      setCorrecting(true);
      setExportError(null);
      try {
        const data = await correct(payload, rule.id, rule.stitch_indices);
        applyPayload(data);
        setGenerateInfo(
          `Correction ${rule.id} appliquée : ${data.indicators.total_points} points après correction.`,
        );
      } catch (error) {
        setGenerateError(
          error instanceof Error ? error.message : "La correction a échoué.",
        );
      } finally {
        setCorrecting(false);
      }
    },
    [applyPayload, payload],
  );

  const handleOptimize = useCallback(async () => {
    if (!payload) return;
    setOptimizing(true);
    setGenerateError(null);
    try {
      const result = await optimize(payload);
      applyPayload(result.payload);
      setOptimizeMessage(optimizeSummary(result.report));
    } catch (error) {
      setGenerateError(
        error instanceof Error ? error.message : "L'optimisation a échoué.",
      );
    } finally {
      setOptimizing(false);
    }
  }, [applyPayload, payload]);

  const handleEdit = useCallback(
    async (operation: EditOperation) => {
      if (!payload) return;
      setEditing(true);
      setEditError(null);
      setEditMessage(null);
      try {
        const data = await editMotif(payload, operation);
        applyPayload(data);
        setEditMessage(data.warnings[0] ?? "Motif édité.");
      } catch (error) {
        setEditError(error instanceof Error ? error.message : "L'édition a échoué.");
      } finally {
        setEditing(false);
      }
    },
    [applyPayload, payload],
  );

  const handleExport = useCallback(async () => {
    if (!payload) return;
    setExporting(true);
    setExportError(null);
    setExportMessage(null);
    try {
      const result = await exportMotif(payload, exportFormat);
      download(result.blob, result.filename);
      const detail =
        result.format === "pes"
          ? `${result.points} points, ${result.colors} couleur(s), ${result.bytes} octets.`
          : `${result.points} points, ${result.records} enregistrements, ${result.bytes} octets.`;
      setExportMessage(`${result.format.toUpperCase()} téléchargé : ${detail}`);
    } catch (error) {
      setExportError(error instanceof Error ? error.message : "L'export a échoué.");
    } finally {
      setExporting(false);
    }
  }, [exportFormat, payload]);

  const handleSheet = useCallback(() => {
    if (!payload) return;
    const html = productionSheetHtml(payload);
    download(new Blob([html], { type: "text/html;charset=utf-8" }), "fiche-production.html");
  }, [payload]);

  const composeNow = useCallback(async () => {
    if (elements.length === 0) return;
    const sequence = ++composeSeq.current;
    setComposing(true);
    setComposeError(null);
    try {
      const result = await composeMotif(
        elements,
        motifNameRef.current,
        machineId,
        fabricId,
      );
      if (sequence !== composeSeq.current) return;
      setComposed(result);
      applyPayload(result);
    } catch (error) {
      if (sequence !== composeSeq.current) return;
      setComposeError(
        error instanceof Error ? error.message : "La composition a échoué.",
      );
    } finally {
      if (sequence === composeSeq.current) setComposing(false);
    }
  }, [applyPayload, elements, fabricId, machineId]);

  // Composition vivante : chaque modification est recalculée après une courte pause.
  useEffect(() => {
    if (elements.length === 0) {
      composeSeq.current += 1;
      setComposed(null);
      setComposing(false);
      setComposeError(null);
      return;
    }
    const timer = window.setTimeout(() => {
      void composeNow();
    }, 350);
    return () => window.clearTimeout(timer);
  }, [composeNow, elements.length]);

  // Changement de machine/tissu hors composition : le motif courant est réévalué
  // (contrôles T9/T10/T11) sans être modifié géométriquement.
  useEffect(() => {
    if (!machineId || !fabricId) return;
    const current = payloadRef.current;
    if (!current || elements.length > 0) return;
    if (current.machine.id === machineId && current.fabric.id === fabricId) return;
    let cancelled = false;
    editMotif(current, { op: "translate", dx: 0, dy: 0 }, machineId, fabricId)
      .then((data) => {
        if (!cancelled) {
          applyPayload(data);
          setGlobalError(null);
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setGlobalError(
            error instanceof Error
              ? error.message
              : "Impossible de réévaluer le motif pour cette machine.",
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, [applyPayload, elements.length, fabricId, machineId]);

  const handleAddCurrentMotif = useCallback(() => {
    if (!payload) return;
    setElements((current) =>
      addElement(current, createMotifElement(payload.motif, nextColorIndex(current))),
    );
  }, [payload]);

  const openMode = useCallback(
    (next: Mode) => {
      setMode(next);
      if (next === "composer" && elements.length > 0) {
        void composeNow();
      }
    },
    [composeNow, elements.length],
  );

  // Alt+A bascule l'aperçu rapide/réaliste, hors champs de saisie.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!event.altKey || event.ctrlKey || event.metaKey) return;
      if (event.key.toLowerCase() !== "a") return;
      const target = event.target as HTMLElement | null;
      if (
        target &&
        (target.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName))
      ) {
        return;
      }
      event.preventDefault();
      setPreviewMode((current) => togglePreviewMode(current));
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Codes desktop : Ctrl/Cmd + 1…5 pour changer d'étape, Ctrl/Cmd + B pour
  // replier l'inspecteur de contexte.
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.altKey) return;
      if (event.key.toLowerCase() === "b") {
        event.preventDefault();
        setContextOpen((open) => !open);
        return;
      }
      const step = Number(event.key);
      if (step >= 1 && step <= MODES.length) {
        event.preventDefault();
        openMode(MODES[step - 1].id);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [openMode]);

  const qualityClass = payload
    ? payload.quality.blocking
      ? "chip danger"
      : payload.quality.failed_count > 0
        ? "chip warn"
        : "chip ok"
    : "chip";

  const activeMode = MODES.find((item) => item.id === mode) ?? MODES[0];
  const qualityLabel = payload
    ? payload.quality.blocking
      ? "Cadre dépassé"
      : payload.quality.failed_count === 0
        ? "Qualité OK"
        : `${payload.quality.failed_count} alerte(s)`
    : "Aucun motif";

  const selectedMachine =
    presets?.machines.find((item) => item.id === machineId) ?? payload?.machine ?? null;
  const hoop = hoopFromMachine(selectedMachine) ?? DEFAULT_HOOP;
  const activeEngine =
    engines?.engines.find((engine) => engine.id === engineId) ?? null;

  return (
    <div
      className={`app desktop-shell${navOpen ? " nav-open" : ""}${
        contextOpen ? " context-open" : ""
      }`}
    >
      <header className="titlebar">
        <div className="titlebar-brand">
          <img className="app-glyph" src="/brand-logo.png" alt="" aria-hidden="true" />
          <div className="titlebar-titles">
            <strong>Atelier de broderie</strong>
            <span>Studio fleur de fil</span>
          </div>
        </div>

        <div className="titlebar-document" aria-label="Document courant">
          <span className="doc-dot" aria-hidden="true" />
          <input
            className="doc-name-input"
            type="text"
            value={motifName}
            onChange={(event) => handleName(event.target.value)}
            placeholder="Sans titre"
            aria-label="Nom du motif"
          />
          <span className="doc-path">/ {activeMode.label}</span>
        </div>

        <div className="titlebar-actions">
          <span className={qualityClass}>{qualityLabel}</span>
          <span className="local-badge">
            <i aria-hidden="true" />
            Local
          </span>
          <button
            type="button"
            className="ghost-icon"
            aria-label={contextOpen ? "Masquer le contexte" : "Afficher le contexte"}
            aria-pressed={contextOpen}
            title="Contexte (Ctrl+B)"
            onClick={() => setContextOpen((open) => !open)}
          >
            ◫
          </button>
        </div>
      </header>

      <div className="workspace">
        <aside className="sidebar">
          <nav className="side-nav" role="tablist" aria-label="Étapes de l'atelier">
            {MODES.map((item) => (
              <button
                key={item.id}
                type="button"
                role="tab"
                aria-selected={mode === item.id}
                className="side-nav-item"
                onClick={() => openMode(item.id)}
                title={`${item.label} (Ctrl+${Number(item.index)})`}
              >
                <span className="nav-icon" data-icon={item.id} aria-hidden="true" />
                <span className="nav-copy">
                  <strong>{item.label}</strong>
                  <small>{item.hint}</small>
                </span>
              </button>
            ))}
          </nav>

          <div className="sidebar-bottom">
            <button
              type="button"
              className="side-settings"
              aria-label="Ouvrir les paramètres"
              title="Paramètres — moteur de numérisation"
              onClick={() => setSettingsOpen(true)}
            >
              <span className="side-settings-icon" aria-hidden="true" />
              <span className="nav-toggle-label">Paramètres</span>
            </button>
            <button
              type="button"
              className="nav-toggle"
              aria-pressed={navOpen}
              aria-label={navOpen ? "Replier la navigation" : "Déployer la navigation"}
              title={navOpen ? "Replier la navigation" : "Déployer la navigation"}
              onClick={() => setNavOpen((open) => !open)}
            >
              <span aria-hidden="true">{navOpen ? "«" : "»"}</span>
              <span className="nav-toggle-label">Replier</span>
            </button>
          </div>
        </aside>

        <section className="workbench">
          <div className="workbench-toolbar">
            <div className="workbench-title">
              <p className="eyebrow">
                Étape {activeMode.index} / {String(MODES.length).padStart(2, "0")}
              </p>
              <h2>{activeMode.label}</h2>
              <p>{activeMode.hint}</p>
            </div>
            <div className="toolbar-side">
              <div className="toolbar-metrics">
                {payload ? (
                  <>
                    <span className="chip">
                      <strong>{payload.indicators.total_points}</strong> points
                    </span>
                    <span className="chip">
                      <strong>{payload.indicators.color_count}</strong> couleur(s)
                    </span>
                    <span className="chip">
                      <strong>
                        {mm(payload.motif.width_mm)} × {mm(payload.motif.height_mm)}
                      </strong>
                    </span>
                    <span className={qualityClass}>{qualityLabel}</span>
                  </>
                ) : (
                  <span className="chip muted">Aucun motif chargé</span>
                )}
              </div>
              <button
                type="button"
                className="toolbar-panel-toggle"
                aria-pressed={contextOpen}
                onClick={() => setContextOpen((open) => !open)}
                title="Afficher ou masquer le panneau d'options (Ctrl+B)"
              >
                <span aria-hidden="true">◫</span>
                Options
              </button>
            </div>
          </div>

          <div className="workbench-body">
            {presetsError ? (
              <p className="alert error" role="alert">
                {presetsError}
              </p>
            ) : null}
            {globalError ? (
              <p className="alert error" role="alert">
                {globalError}
              </p>
            ) : null}

            {mode === "digitaliser" ? (
              <PatternSection
                payload={payload}
                hoop={hoop}
                highlight={highlight}
                previewMode={previewMode}
                onPreviewModeChange={handlePreviewMode}
                fill
                showIndicators={false}
              />
            ) : null}

            {mode === "editer" ? (
              <EditSection
                payload={payload}
                hoop={hoop}
                previewMode={previewMode}
                onPreviewModeChange={handlePreviewMode}
                busy={editing}
                error={editError}
                message={editMessage}
                onEdit={handleEdit}
              />
            ) : null}

            {mode === "composer" ? (
              <ComposeSection
                elements={elements}
                onChange={setElements}
                payload={composed}
                hoop={hoop}
                previewMode={previewMode}
                onPreviewModeChange={handlePreviewMode}
                busy={composing}
                error={composeError}
                canAddCurrentMotif={payload !== null}
                onAddCurrentMotif={handleAddCurrentMotif}
              />
            ) : null}

            {mode === "verifier" ? (
              <PatternSection
                payload={payload}
                hoop={hoop}
                highlight={highlight}
                previewMode={previewMode}
                onPreviewModeChange={handlePreviewMode}
                fill
                showIndicators={false}
              />
            ) : null}

            {mode === "exporter" ? (
              <PreviewSection
                payload={payload}
                hoop={hoop}
                previewMode={previewMode}
                onPreviewModeChange={handlePreviewMode}
                simulation={simulation}
                onSimulation={setSimulation}
              />
            ) : null}
          </div>
        </section>

        <ContextRail
          presets={presets}
          machineId={machineId}
          fabricId={fabricId}
          payload={payload}
          onMachine={setMachineId}
          onFabric={setFabricId}
          onVerify={() => setMode("verifier")}
          optionsLabel={
            mode === "digitaliser"
              ? "Artwork & génération"
              : mode === "verifier"
                ? "Contrôle qualité"
                : mode === "exporter"
                  ? "Export"
                  : undefined
          }
          options={
            mode === "digitaliser" ? (
              <>
                <ArtworkSection
                  artwork={artwork}
                  error={artworkError}
                  onFile={handleFile}
                  onClear={handleClearArtwork}
                />
                <GenerateSection
                  loading={loading}
                  canGenerate={canGenerateArtwork(artwork)}
                  isRaster={artwork?.kind === "image"}
                  bitmapSettings={bitmapSettings}
                  engineName={activeEngine?.name ?? null}
                  error={generateError}
                  info={generateInfo}
                  warnings={warnings}
                  payload={payload}
                  onBitmapSettings={setBitmapSettings}
                  onGenerate={handleGenerate}
                  onDemo={handleDemo}
                />
              </>
            ) : mode === "verifier" ? (
              <QualitySection
                quality={payload?.quality ?? null}
                highlight={highlight}
                busy={correcting}
                onHighlight={setHighlight}
                onCorrect={handleCorrect}
                onOptimize={handleOptimize}
                optimizeBusy={optimizing}
                optimizeMessage={optimizeMessage}
              />
            ) : mode === "exporter" ? (
              <ExportSection
                payload={payload}
                hoop={hoop}
                previewMode={previewMode}
                onPreviewModeChange={handlePreviewMode}
                busy={exporting}
                format={exportFormat}
                message={exportMessage}
                error={exportError}
                onFormat={setExportFormat}
                onExport={handleExport}
                onSheet={handleSheet}
              />
            ) : undefined
          }
        />
      </div>

      <footer className="statusbar">
        <span className="status-item">
          <i className={`status-dot${presets ? " online" : ""}`} aria-hidden="true" />
          {presets ? "Moteur local connecté" : "Connexion au moteur…"}
        </span>
        <span className="status-sep" aria-hidden="true" />
        <span>{payload ? `${payload.indicators.total_points} points` : "Prêt"}</span>
        <span className="status-sep" aria-hidden="true" />
        <span className="status-machine">{hoop.label}</span>
        <span className="status-sep" aria-hidden="true" />
        <span className="status-engine" title={activeEngine?.description ?? ""}>
          {activeEngine ? activeEngine.name : "Moteur…"}
        </span>
        <span className="status-spacer" />
        <span className="status-tip">Ctrl+1…5 étapes · Ctrl+B contexte · Alt+A aperçu</span>
        <span className="status-sep" aria-hidden="true" />
        <span>DST · PES</span>
        <span className="status-sep" aria-hidden="true" />
        <span>v0.1</span>
      </footer>

      <SettingsDialog
        open={settingsOpen}
        engines={engines}
        activeId={engineId}
        error={enginesError}
        onSelect={(id) => {
          setEngineId(id);
          setGenerateInfo(
            engines?.engines.find((engine) => engine.id === id)?.name
              ? `Moteur actif : ${engines.engines.find((engine) => engine.id === id)?.name}.`
              : null,
          );
        }}
        onClose={() => setSettingsOpen(false)}
      />
    </div>
  );

}
