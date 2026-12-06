//! Export DST Tajima (spec technique §6.1), porté à l'identique de
//! `sources/engine/dst.py`.
//!
//! - en-tête ASCII de 512 octets (LA, ST, CO, +X/-X/+Y/-Y, AX, AY, MX, MY, PD) ;
//! - enregistrements de 3 octets, coordonnées en 0,1 mm encodées en ternaire
//!   pondéré ±1, ±3, ±9, ±27, ±81 (axe Y inversé dans le fichier) ;
//! - déplacement > 12,1 mm découpé en plusieurs enregistrements ;
//! - codes de contrôle : jump 0x83, changement de couleur 0xC3, fin 0xF3 ;
//! - coupe = trois jumps de déplacement net nul (2,2) (-4,-4) (2,2).

use crate::model::{Motif, StitchType};

pub const DST_HEADER_SIZE: usize = 512;
pub const DST_UNIT_PER_MM: f64 = 10.0;
pub const DST_MAX_DISPLACEMENT_UNITS: i32 = 121;

pub const FLAG_STITCH: u8 = 0;
pub const FLAG_JUMP: u8 = 1;
pub const FLAG_COLOR_CHANGE: u8 = 2;
pub const FLAG_END: u8 = 3;
pub const FLAG_TRIM: u8 = 4;

/// Résultat d'un export DST.
#[derive(Debug, Clone)]
pub struct DstExport {
    pub data: Vec<u8>,
    /// Nombre d'enregistrements de 3 octets dans le corps (enregistrement de
    /// fin compris).
    pub records: usize,
    /// Nombre de points du motif exporté.
    pub stitch_count: usize,
    pub color_changes: u32,
}

/// Encode un enregistrement DST de 3 octets (dx, dy en unités de 0,1 mm).
pub fn encode_record(dx: i32, dy: i32, flags: u8) -> Result<[u8; 3], String> {
    if !(-121..=121).contains(&dx) || !(-121..=121).contains(&dy) {
        return Err("déplacement hors portée (+/-121 unités)".to_string());
    }

    let mut x = dx;
    let mut y = -dy; // le format DST inverse l'axe Y
    let mut b0: u8 = 0;
    let mut b1: u8 = 0;
    let mut b2: u8 = 0;

    if flags == FLAG_JUMP {
        b2 |= 0x80;
    }

    if flags == FLAG_STITCH || flags == FLAG_JUMP {
        b2 |= 0x03;
        if x > 40 {
            b2 |= 0x04;
            x -= 81;
        }
        if x < -40 {
            b2 |= 0x08;
            x += 81;
        }
        if x > 13 {
            b1 |= 0x04;
            x -= 27;
        }
        if x < -13 {
            b1 |= 0x08;
            x += 27;
        }
        if x > 4 {
            b0 |= 0x04;
            x -= 9;
        }
        if x < -4 {
            b0 |= 0x08;
            x += 9;
        }
        if x > 1 {
            b1 |= 0x01;
            x -= 3;
        }
        if x < -1 {
            b1 |= 0x02;
            x += 3;
        }
        if x > 0 {
            b0 |= 0x01;
            x -= 1;
        }
        if x < 0 {
            b0 |= 0x02;
            x += 1;
        }
        if x != 0 {
            return Err("décomposition X impossible".to_string());
        }

        if y > 40 {
            b2 |= 0x20;
            y -= 81;
        }
        if y < -40 {
            b2 |= 0x10;
            y += 81;
        }
        if y > 13 {
            b1 |= 0x20;
            y -= 27;
        }
        if y < -13 {
            b1 |= 0x10;
            y += 27;
        }
        if y > 4 {
            b0 |= 0x20;
            y -= 9;
        }
        if y < -4 {
            b0 |= 0x10;
            y += 9;
        }
        if y > 1 {
            b1 |= 0x80;
            y -= 3;
        }
        if y < -1 {
            b1 |= 0x40;
            y += 3;
        }
        if y > 0 {
            b0 |= 0x80;
            y -= 1;
        }
        if y < 0 {
            b0 |= 0x40;
            y += 1;
        }
        if y != 0 {
            return Err("décomposition Y impossible".to_string());
        }
    } else if flags == FLAG_COLOR_CHANGE {
        b2 = 0xC3;
    } else if flags == FLAG_END {
        b2 = 0xF3;
    } else {
        return Err(format!("drapeau DST inconnu : {flags}"));
    }

    Ok([b0, b1, b2])
}

/// Décode un enregistrement DST : (dx, dy en unités, drapeau).
pub fn decode_record(record: &[u8]) -> Result<(i32, i32, u8), String> {
    if record.len() != 3 {
        return Err("un enregistrement DST fait 3 octets".to_string());
    }
    let (b0, b1, b2) = (record[0], record[1], record[2]);

    let mut x = (b2 as i32 >> 2 & 1) * 81
        + (b2 as i32 >> 3 & 1) * -81
        + (b1 as i32 >> 2 & 1) * 27
        + (b1 as i32 >> 3 & 1) * -27
        + (b0 as i32 >> 2 & 1) * 9
        + (b0 as i32 >> 3 & 1) * -9
        + (b1 as i32 & 1) * 3
        + (b1 as i32 >> 1 & 1) * -3
        + (b0 as i32 & 1)
        + (b0 as i32 >> 1 & 1) * -1;
    let mut y = (b2 as i32 >> 5 & 1) * 81
        + (b2 as i32 >> 4 & 1) * -81
        + (b1 as i32 >> 5 & 1) * 27
        + (b1 as i32 >> 4 & 1) * -27
        + (b0 as i32 >> 5 & 1) * 9
        + (b0 as i32 >> 4 & 1) * -9
        + (b1 as i32 >> 7 & 1) * 3
        + (b1 as i32 >> 6 & 1) * -3
        + (b0 as i32 >> 7 & 1)
        + (b0 as i32 >> 6 & 1) * -1;
    y = -y;
    let _ = &mut x;

    let flag = if b2 & 0xF3 == 0xF3 {
        FLAG_END
    } else if b2 & 0xC3 == 0xC3 {
        FLAG_COLOR_CHANGE
    } else if b2 & 0x83 == 0x83 {
        FLAG_JUMP
    } else {
        FLAG_STITCH
    };
    Ok((x, y, flag))
}

fn movement_records(mut dx: i64, mut dy: i64, flags: u8) -> Result<Vec<[u8; 3]>, String> {
    let mut records = Vec::new();
    while dx != 0 || dy != 0 {
        let cx = dx.clamp(-121, 121) as i32;
        let cy = dy.clamp(-121, 121) as i32;
        records.push(encode_record(cx, cy, flags)?);
        dx -= cx as i64;
        dy -= cy as i64;
    }
    if records.is_empty() {
        records.push(encode_record(0, 0, flags)?);
    }
    Ok(records)
}

fn trim_records() -> Result<Vec<[u8; 3]>, String> {
    Ok(vec![
        encode_record(2, 2, FLAG_JUMP)?,
        encode_record(-4, -4, FLAG_JUMP)?,
        encode_record(2, 2, FLAG_JUMP)?,
    ])
}

/// Conversion mm -> unités de 0,1 mm avec l'arrondi « demi-pair » de Python
/// (`round()`), indispensable à la parité octet-pour-octet.
fn to_units(value_mm: f64) -> i64 {
    (value_mm * DST_UNIT_PER_MM).round_ties_even() as i64
}

#[allow(clippy::too_many_arguments)]
fn build_header(
    name: &str,
    stitch_count: usize,
    color_changes: u32,
    min_x: i64,
    min_y: i64,
    max_x: i64,
    max_y: i64,
    ax: i64,
    ay: i64,
) -> Result<Vec<u8>, String> {
    let safe_name: String = name
        .chars()
        .map(|c| if c.is_ascii() { c } else { '?' })
        .take(16)
        .collect();
    let mut header = String::new();
    header.push_str(&format!("LA:{safe_name:<16}\r"));
    header.push_str(&format!("ST:{stitch_count:7}\r"));
    header.push_str(&format!("CO:{color_changes:3}\r"));
    header.push_str(&format!("+X:{:5}\r", max_x.abs()));
    header.push_str(&format!("-X:{:5}\r", min_x.abs()));
    header.push_str(&format!("+Y:{:5}\r", max_y.abs()));
    header.push_str(&format!("-Y:{:5}\r", min_y.abs()));
    header.push_str(&format!(
        "AX:{}{:5}\r",
        if ax >= 0 { "+" } else { "-" },
        ax.abs()
    ));
    header.push_str(&format!(
        "AY:{}{:5}\r",
        if ay >= 0 { "+" } else { "-" },
        ay.abs()
    ));
    header.push_str(&format!("MX:{:5}\r", max_x.abs()));
    header.push_str(&format!("MY:{:5}\r", max_y.abs()));
    header.push_str(&format!("PD:{:>6}\r", "******"));

    let mut bytes = header.into_bytes();
    bytes.push(0x1a);
    if bytes.len() > DST_HEADER_SIZE {
        return Err("en-tête DST trop long pour 512 octets".to_string());
    }
    bytes.resize(DST_HEADER_SIZE, b' ');
    Ok(bytes)
}

/// Sérialise un motif au format DST Tajima.
pub fn export_dst(motif: &Motif) -> Result<DstExport, String> {
    let stitches = &motif.stitches;

    let (min_x, max_x, min_y, max_y) = if stitches.is_empty() {
        (0, 0, 0, 0)
    } else {
        let xs: Vec<i64> = stitches.iter().map(|s| to_units(s.x)).collect();
        let ys: Vec<i64> = stitches.iter().map(|s| to_units(s.y)).collect();
        (
            *xs.iter().min().unwrap(),
            *xs.iter().max().unwrap(),
            *ys.iter().min().unwrap(),
            *ys.iter().max().unwrap(),
        )
    };

    let mut records: Vec<[u8; 3]> = Vec::new();
    let mut prev_x: i64 = 0;
    let mut prev_y: i64 = 0;
    let mut prev_color: Option<u32> = None;
    let mut color_changes: u32 = 0;

    for stitch in stitches {
        if prev_color.is_none() {
            prev_color = Some(stitch.color_index);
        } else if Some(stitch.color_index) != prev_color {
            records.push(encode_record(0, 0, FLAG_COLOR_CHANGE)?);
            color_changes += 1;
            prev_color = Some(stitch.color_index);
        }

        if stitch.stitch_type == StitchType::Trim {
            records.extend(trim_records()?);
            continue;
        }

        let target_x = to_units(stitch.x);
        let target_y = to_units(stitch.y);
        let dx = target_x - prev_x;
        let dy = target_y - prev_y;
        let flag = if stitch.stitch_type == StitchType::Jump {
            FLAG_JUMP
        } else {
            FLAG_STITCH
        };
        records.extend(movement_records(dx, dy, flag)?);
        prev_x = target_x;
        prev_y = target_y;
    }

    let header = build_header(
        &motif.name,
        records.len(),
        color_changes,
        min_x,
        min_y,
        max_x,
        max_y,
        prev_x,
        -prev_y,
    )?;

    let mut data = header;
    for r in &records {
        data.extend_from_slice(r);
    }
    let end = encode_record(0, 0, FLAG_END)?;
    data.extend_from_slice(&end);

    Ok(DstExport {
        records: (data.len() - DST_HEADER_SIZE) / 3,
        data,
        stitch_count: stitches.len(),
        color_changes,
    })
}

/// Lit un champ de l'en-tête DST (`ST:`, `CO:`…) — utile aux tests.
pub fn header_field(data: &[u8], field: &str) -> Option<String> {
    if data.len() < DST_HEADER_SIZE {
        return None;
    }
    let header = String::from_utf8_lossy(&data[..DST_HEADER_SIZE]);
    header
        .split(field)
        .nth(1)
        .and_then(|rest| rest.split('\r').next())
        .map(|v| v.trim().to_string())
}
