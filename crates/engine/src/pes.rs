//! Export PES (Brother / Baby Lock) — étape 1 de BL-501.
//!
//! Structure produite, lue par le décodeur de référence du projet
//! (`tests/moteur/pes.py`) :
//!
//! - en-tête `#PES0001` (8 octets) suivi de la position du bloc PEC (u32 LE) ;
//! - bloc PEC : `LA:` + libellé 16 octets, en-tête fixe, nombre de changements
//!   de couleur, table des couleurs (un octet = index de palette), remplissage
//!   jusqu'à 0x1D0, taille du
//!   bloc sur 3 octets, 0x0B octets réservés, puis les enregistrements ;
//! - enregistrements : chaque axe est codé sur 7 bits signés (-63..63) ou sur
//!   12 bits signés précédés de `0x80` et des drapeaux saut (0x10) / coupe
//!   (0x20) ; les changements de couleur sont `FE B0 <index>` ; fin `FF 00` ;
//! - coordonnées en 0,1 mm, cumulées depuis l'origine.
//!
//! Limite assumée : c'est un PES **minimal** (bloc PEC directement après
//! l'en-tête, sans la section PES étendue des logiciels commerciaux). Il est
//! vérifié octet par octet par le décodeur du projet ; la validation sur une
//! Brother réelle reste à faire par le PO.

use crate::model::{Motif, StitchType};

pub const PES_MAGIC: &[u8] = b"#PES0001";
pub const PES_UNIT_PER_MM: f64 = 10.0;
pub const PEC_BLOCK_FIXED: usize = 0x1D0;

const FLAG_LONG: u8 = 0x80;
const FLAG_JUMP: u8 = 0x10;
const FLAG_TRIM: u8 = 0x20;
const COLOR_CHANGE: [u8; 2] = [0xFE, 0xB0];
const END: [u8; 2] = [0xFF, 0x00];
const MAX_COORD: i32 = 2047;

#[derive(Debug, Clone)]
pub struct PesExport {
    pub data: Vec<u8>,
    /// Nombre de points du motif exporté.
    pub stitches: usize,
    pub color_changes: u32,
    pub color_count: u32,
}

fn to_units(value_mm: f64) -> i32 {
    (value_mm * PES_UNIT_PER_MM).round_ties_even() as i32
}

fn encode_axis(value: i32, flags: u8, out: &mut Vec<u8>) {
    if flags == 0 && (-63..=63).contains(&value) {
        out.push((value & 0x7F) as u8);
        return;
    }
    let code = (value & 0xFFF) as u16;
    out.push(FLAG_LONG | flags | ((code >> 8) as u8 & 0x0F));
    out.push((code & 0xFF) as u8);
}

/// Encode un déplacement, découpé si un axe dépasse la portée de 12 bits.
fn encode_movement(mut dx: i32, mut dy: i32, flags: u8, out: &mut Vec<u8>) {
    loop {
        let cx = dx.clamp(-(MAX_COORD + 1), MAX_COORD);
        let cy = dy.clamp(-(MAX_COORD + 1), MAX_COORD);
        encode_axis(cx, flags, out);
        encode_axis(cy, flags, out);
        dx -= cx;
        dy -= cy;
        if dx == 0 && dy == 0 {
            break;
        }
    }
}

/// Sérialise un motif au format PES (bloc PEC).
pub fn export_pes(motif: &Motif) -> Result<PesExport, String> {
    if motif.stitches.is_empty() {
        return Err("aucun point à exporter : le motif est vide".to_string());
    }

    // Ordre de première apparition des couleurs.
    let mut color_order: Vec<u32> = Vec::new();
    for stitch in &motif.stitches {
        if !color_order.contains(&stitch.color_index) {
            color_order.push(stitch.color_index);
        }
    }
    let color_changes = color_order.len().saturating_sub(1);
    if color_changes > 0xFE {
        return Err("trop de changements de couleur pour le format PES".to_string());
    }
    if color_changes >= PEC_BLOCK_FIXED {
        return Err("table de couleurs PES trop grande".to_string());
    }

    let mut records: Vec<u8> = Vec::new();
    let mut prev_x = 0i32;
    let mut prev_y = 0i32;
    let mut prev_slot: Option<usize> = None;

    for stitch in &motif.stitches {
        let slot = color_order
            .iter()
            .position(|c| *c == stitch.color_index)
            .ok_or_else(|| "couleur de point incohérente".to_string())?;
        if prev_slot != Some(slot) {
            if prev_slot.is_some() {
                records.extend_from_slice(&COLOR_CHANGE);
                records.push(slot as u8);
            }
            prev_slot = Some(slot);
        }

        let target_x = to_units(stitch.x);
        let target_y = to_units(stitch.y);
        match stitch.stitch_type {
            StitchType::Trim => {
                // Coupe à la position courante : aucun déplacement.
                encode_movement(0, 0, FLAG_TRIM, &mut records);
            }
            StitchType::Jump => {
                encode_movement(
                    target_x - prev_x,
                    target_y - prev_y,
                    FLAG_JUMP,
                    &mut records,
                );
                prev_x = target_x;
                prev_y = target_y;
            }
            _ => {
                encode_movement(target_x - prev_x, target_y - prev_y, 0, &mut records);
                prev_x = target_x;
                prev_y = target_y;
            }
        }
    }

    let label: String = motif
        .name
        .chars()
        .map(|c| if c.is_ascii() { c } else { '?' })
        .take(16)
        .collect();

    let mut block: Vec<u8> = Vec::with_capacity(PEC_BLOCK_FIXED + records.len());
    block.extend_from_slice(b"LA:");
    block.extend_from_slice(format!("{label:<16}").as_bytes());
    block.extend(std::iter::repeat_n(0u8, 0x0F));
    block.extend_from_slice(&[1, 1]); // icône PEC (largeur, hauteur)
    block.extend(std::iter::repeat_n(0u8, 0x0C));
    block.push(color_changes as u8);
    // Le bloc PEC stocke un octet par couleur : index dans la palette
    // standard de la machine (pas de RVB). On utilise l'ordre de première
    // apparition, ce qui donne une table stable et lisible par le décodeur.
    for slot in 0..=color_changes {
        block.push(slot as u8);
    }
    let padding = PEC_BLOCK_FIXED - color_changes;
    block.extend(std::iter::repeat_n(0u8, padding));
    let block_size = (records.len() + END.len()) as u32;
    block.extend_from_slice(&[
        (block_size & 0xFF) as u8,
        ((block_size >> 8) & 0xFF) as u8,
        ((block_size >> 16) & 0xFF) as u8,
    ]);
    block.extend(std::iter::repeat_n(0u8, 0x0B));
    block.extend_from_slice(&records);
    block.extend_from_slice(&END);

    let mut data = Vec::with_capacity(PES_MAGIC.len() + 4 + block.len());
    data.extend_from_slice(PES_MAGIC);
    data.extend_from_slice(&(12u32).to_le_bytes());
    data.extend_from_slice(&block);

    Ok(PesExport {
        data,
        stitches: motif.stitches.len(),
        color_changes: color_changes as u32,
        color_count: color_order.len() as u32,
    })
}
