import { useRef, useState } from "react";

import Section from "./Section";

export interface ArtworkState {
  file: File;
  previewUrl: string;
  kind: "svg" | "image";
}

interface Props {
  artwork: ArtworkState | null;
  error: string | null;
  onFile: (file: File) => void;
  onClear: () => void;
}

export default function ArtworkSection({ artwork, error, onFile, onClear }: Props) {
  const inputRef = useRef<HTMLInputElement | null>(null);
  const [dragging, setDragging] = useState(false);

  return (
    <Section
      number={1}
      title="Artwork"
      hint="Glissez un fichier ou choisissez-le. Le SVG est brodé ; PNG et JPEG sont seulement prévisualisés pour l'instant."
    >
      <div
        className={`dropzone${dragging ? " dragging" : ""}`}
        onDragOver={(event) => {
          event.preventDefault();
          setDragging(true);
        }}
        onDragLeave={() => setDragging(false)}
        onDrop={(event) => {
          event.preventDefault();
          setDragging(false);
          const file = event.dataTransfer.files.item(0);
          if (file) onFile(file);
        }}
      >
        <p>Déposez un fichier ici</p>
        <button type="button" className="secondary" onClick={() => inputRef.current?.click()}>
          Choisir un fichier…
        </button>
        <input
          ref={inputRef}
          type="file"
          accept=".svg,image/svg+xml,image/png,image/jpeg"
          className="visually-hidden"
          onChange={(event) => {
            const file = event.target.files?.item(0);
            if (file) onFile(file);
            event.target.value = "";
          }}
        />
      </div>

      {error ? (
        <p className="alert error" role="alert">
          {error}
        </p>
      ) : null}

      {artwork ? (
        <div className="artwork-preview">
          <img src={artwork.previewUrl} alt={`Aperçu de ${artwork.file.name}`} />
          <div>
            <p className="filename">{artwork.file.name}</p>
            <p className="hint">
              {artwork.kind === "svg"
                ? "SVG prêt à être généré."
                : "Image d'aperçu : la génération depuis une photo arrive plus tard (réponse 422 en attendant)."}
            </p>
            <button type="button" className="link" onClick={onClear}>
              Retirer l'artwork
            </button>
          </div>
        </div>
      ) : (
        <p className="hint">Aucun artwork chargé.</p>
      )}
    </Section>
  );
}
