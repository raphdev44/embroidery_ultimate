//! Interface de numérisation interchangeable (artwork → motif).
//!
//! Tout le reste de l'application ne dépend que de [`Digitizer`] et du
//! [`DigitizerRegistry`] : une implémentation alternative (autre segmentation,
//! autre classement des formes, autre ordonnancement) se branche sans modifier
//! l'API ni le front. Le moteur livré reste [`ClassicDigitizer`], sélectionné
//! par défaut.
//!
//! Sélection :
//! - par requête : champ multipart `digitizer` (ou `engine`) de `/api/generate` ;
//! - au démarrage : variable d'environnement `DIGITIZER` (un identifiant
//!   inconnu laisse le moteur par défaut en place, avec un avertissement sur
//!   la sortie d'erreur) ;
//! - par programmation : [`DigitizerRegistry::register`] pour un registre
//!   local, ou [`registry`] pour le registre global.
//!
//! Pour ajouter une implémentation : créer une structure qui implémente
//! [`Digitizer`], puis l'enregistrer dans le registre utilisé par le serveur.

use std::env;
use std::error::Error;
use std::fmt;
use std::sync::OnceLock;

use serde::Serialize;

use crate::assign::Assignment;
use crate::bitmap::BitmapOptions;
use crate::model::Motif;
use crate::presets::{FabricProfile, MachineProfile};

mod classic;
mod moteur_h;

pub use classic::{CLASSIC_DIGITIZER_ID, ClassicDigitizer};
pub use moteur_h::{MOTEUR_H_DIGITIZER_ID, MoteurHDigitizer};

/// Métadonnées d'une implémentation de numérisation.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct DigitizerInfo {
    /// Identifiant stable, utilisé par l'API et la variable `DIGITIZER`.
    pub id: &'static str,
    /// Nom lisible affiché à l'utilisateur.
    pub name: &'static str,
    /// Description courte du procédé.
    pub description: &'static str,
}

/// Entrées d'une numérisation : l'artwork brut et les réglages applicables.
#[derive(Debug, Clone, Copy)]
pub struct DigitizeRequest<'a> {
    /// Contenu du fichier reçu (SVG, PNG ou JPEG).
    pub bytes: &'a [u8],
    /// Réglages bitmap (couleurs, taille, fond, lissage, limite satin).
    pub bitmap_options: &'a BitmapOptions,
    /// Recette tissu (densité, longueur de point, sous-couche).
    pub fabric: &'a FabricProfile,
    /// Profil machine choisi (invariant de longueur de point bitmaps).
    pub machine: &'a MachineProfile,
}

/// Résultat d'une numérisation.
#[derive(Debug, Clone)]
pub struct Digitized {
    pub motif: Motif,
    /// Trace de l'affectation de chaque forme ou composante.
    pub assignment: Vec<Assignment>,
    pub warnings: Vec<String>,
    /// Source reconnue : `"bitmap"` ou `"svg"`.
    pub source: &'static str,
}

/// Erreur de numérisation, déjà rédigée pour l'utilisateur (français).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DigitizeError {
    message: String,
}

impl DigitizeError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for DigitizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl Error for DigitizeError {}

impl From<String> for DigitizeError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

impl From<&str> for DigitizeError {
    fn from(message: &str) -> Self {
        Self::new(message)
    }
}

/// Contrat que doit respecter un moteur de numérisation.
///
/// L'implémentation reçoit le fichier brut : elle choisit elle-même son mode
/// d'analyse (SVG vectoriel, bitmap, autre) et renvoie un motif prêt à
/// contrôler, simuler et exporter. Elle doit être sans état partagé mutable
/// (`Send + Sync`) : le registre peut l'appeler depuis plusieurs requêtes.
pub trait Digitizer: Send + Sync {
    fn info(&self) -> DigitizerInfo;

    fn digitize(&self, request: &DigitizeRequest<'_>) -> Result<Digitized, DigitizeError>;
}

/// Registre ordonné des moteurs disponibles.
pub struct DigitizerRegistry {
    entries: Vec<Box<dyn Digitizer>>,
    default_id: String,
}

impl Default for DigitizerRegistry {
    fn default() -> Self {
        Self::with_builtins()
    }
}

impl DigitizerRegistry {
    /// Registre livré avec l'application : moteur classique par défaut et
    /// Moteur H.
    pub fn with_builtins() -> Self {
        let mut registry = Self {
            entries: Vec::new(),
            default_id: String::new(),
        };
        registry.register(Box::new(ClassicDigitizer));
        registry.register(Box::new(MoteurHDigitizer));
        registry
    }

    /// Registre global tel que configuré par `DIGITIZER` au démarrage.
    ///
    /// Un identifiant inconnu n'empêche pas le démarrage : le moteur par
    /// défaut est conservé et un avertissement est écrit sur la sortie
    /// d'erreur pour que la configuration fautive reste visible.
    pub fn from_env() -> Self {
        let mut registry = Self::with_builtins();
        if let Ok(raw) = env::var(DIGITIZER_ENV) {
            let id = raw.trim();
            if !id.is_empty() && !registry.set_default(id) {
                eprintln!(
                    "Moteur de numérisation « {id} » inconnu ({DIGITIZER_ENV}) : \
                     moteur « {} » utilisé. Moteurs disponibles : {}.",
                    registry.default_id,
                    registry.ids().join(", ")
                );
            }
        }
        registry
    }

    /// Enregistre un moteur ; un identifiant déjà présent est remplacé.
    pub fn register(&mut self, digitizer: Box<dyn Digitizer>) {
        let id = digitizer.info().id;
        match self
            .entries
            .iter_mut()
            .find(|existing| existing.info().id == id)
        {
            Some(slot) => *slot = digitizer,
            None => self.entries.push(digitizer),
        }
        if self.default_id.is_empty() {
            self.default_id = id.to_string();
        }
    }

    /// Change le moteur par défaut ; renvoie `false` si l'identifiant est inconnu.
    pub fn set_default(&mut self, id: &str) -> bool {
        if self.find(id).is_some() {
            self.default_id = id.to_string();
            true
        } else {
            false
        }
    }

    pub fn default_id(&self) -> &str {
        &self.default_id
    }

    pub fn find(&self, id: &str) -> Option<&dyn Digitizer> {
        self.entries
            .iter()
            .map(|entry| entry.as_ref())
            .find(|entry| entry.info().id == id)
    }

    pub fn default(&self) -> &dyn Digitizer {
        self.find(&self.default_id)
            .or_else(|| self.entries.first().map(|entry| entry.as_ref()))
            .expect("le registre contient au moins le moteur classique")
    }

    pub fn engines(&self) -> impl Iterator<Item = &dyn Digitizer> {
        self.entries.iter().map(|entry| entry.as_ref())
    }

    pub fn ids(&self) -> Vec<&str> {
        self.engines().map(|engine| engine.info().id).collect()
    }

    /// Résout l'identifiant demandé (`None` = moteur par défaut).
    pub fn resolve(&self, id: Option<&str>) -> Result<&dyn Digitizer, DigitizeError> {
        match id.map(str::trim) {
            Some(id) if !id.is_empty() => self.find(id).ok_or_else(|| {
                DigitizeError::new(format!(
                    "Moteur de numérisation inconnu : « {id} ». Moteurs disponibles : {}.",
                    self.ids().join(", ")
                ))
            }),
            _ => Ok(self.default()),
        }
    }
}

/// Registre global du serveur, construit une fois depuis l'environnement.
pub fn registry() -> &'static DigitizerRegistry {
    static REGISTRY: OnceLock<DigitizerRegistry> = OnceLock::new();
    REGISTRY.get_or_init(DigitizerRegistry::from_env)
}

/// Variable d'environnement qui choisit le moteur au démarrage.
pub const DIGITIZER_ENV: &str = "DIGITIZER";
