//! The title's FidelityFX upscaler path on Series X (`VICTORY_UPSCALER_PATH=<mode>`): the stock Series X image
//! upscales with its own temporal pass (renderer 6) and never calls FidelityFX, so a PC upscaler
//! (`VICTORY_FSR_DLL`, OptiScaler: DLSS, XeSS, FSR) has nothing to take over. Patched before the image is
//! mapped, the title renders through its FidelityFX path (renderer 7, as Series S does) with the scene at
//! `mode`'s scale of the output, and `victory_hle::modules::fidelityfx` hands those calls to the PC DLL.
//!
//! Ported from foxhound (readmet3xt-lab/foxhound, `apps/victory/src/native_1440p.rs`, `prepare_upscaler`,
//! GPL-3.0-or-later), itself from DexNom's fork (`prepare_fsr_4k`). Every patched instruction is checked
//! against the stock bytes of the retail build first; nothing is written if one differs.

use anyhow::{Context, Result, bail, ensure};
use victory_loader::PreparedImage;

const RETAIL_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// The title's own temporal pass's scene scale (2/3 on Series X: a 2560x1440 scene for a 4K output).
const TEMPORAL_SCALE: u32 = 0x028f_1e7e;
/// The renderer selection: `mov eax, 6; cmovne eax, ecx` (the temporal pass, or on Series S with the
/// upscaler there the FidelityFX path, 7).
const RENDERER_SELECTION: u32 = 0x007e_9421;
const STOCK_RENDERER_SELECTION: [u8; 8] = [0xb8, 6, 0, 0, 0, 0x0f, 0x45, 0xc1];
/// The FidelityFX path's render size: the console check's result (Series S) is noted as the FidelityFX
/// quality mode and picks the scaled branch (`movzx eax, al; mov [r14+0x90], eax; test al, al; jne`).
const UPSCALER_SIZING: u32 = 0x028e_f69a;
const STOCK_UPSCALER_SIZING: [u8; 14] = [0x0f, 0xb6, 0xc0, 0x41, 0x89, 0x86, 0x90, 0, 0, 0, 0x84, 0xc0, 0x75, 0x0a];
/// The native branch's load of 1.0, and the scaled branch's of the scale.
const NATIVE_LOAD: u32 = 0x028e_f6a8;
const STOCK_NATIVE_LOAD: [u8; 10] = [0xc5, 0xfa, 0x10, 0x05, 0x28, 0x78, 0x6d, 0x03, 0xeb, 0x08];
const SCALED_LOAD: u32 = 0x028e_f6b2;
const STOCK_SCALED_LOAD: [u8; 8] = [0xc5, 0xfa, 0x10, 0x05, 0xa2, 0xe2, 0x86, 0x03];
/// The scale the scaled branch loads (shared with other code: not written).
const UPSCALER_SCALE: u32 = 0x0615_d95c;

/// The scene's share of the output, with the FidelityFX quality mode of the same ratio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    Native,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}

impl Mode {
    pub(crate) fn parse(text: &str) -> Result<Self> {
        Ok(match text.trim().to_ascii_lowercase().as_str() {
            "native" | "dlaa" | "aa" => Mode::Native,
            "quality" | "1" => Mode::Quality,
            "balanced" => Mode::Balanced,
            "performance" => Mode::Performance,
            "ultra" | "ultraperformance" | "ultra-performance" => Mode::UltraPerformance,
            other => bail!("VICTORY_UPSCALER_PATH={other:?}: native, quality, balanced, performance or ultra"),
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Mode::Native => "native",
            Mode::Quality => "quality",
            Mode::Balanced => "balanced",
            Mode::Performance => "performance",
            Mode::UltraPerformance => "ultra",
        }
    }

    pub(crate) fn scale(self) -> f32 {
        match self {
            Mode::Native => 1.0,
            Mode::Quality => 2.0 / 3.0,
            Mode::Balanced => 0.58,
            Mode::Performance => 0.5,
            Mode::UltraPerformance => 1.0 / 3.0,
        }
    }

    fn ffx_mode(self) -> u8 {
        match self {
            Mode::Native => 0,
            Mode::Quality => 1,
            Mode::Balanced => 2,
            Mode::Performance => 3,
            Mode::UltraPerformance => 4,
        }
    }
}

/// Makes the title render through its FidelityFX path at `mode`'s scale of the output.
pub(crate) fn prepare(image: &mut PreparedImage, mode: Mode) -> Result<()> {
    ensure!(
        image.original_hash.to_hex().as_str() == RETAIL_BUILD,
        "the FidelityFX path is only known for the retail build {RETAIL_BUILD}"
    );
    ensure!(*field::<8>(image, RENDERER_SELECTION)? == STOCK_RENDERER_SELECTION, "unexpected renderer selection");
    ensure!(*field::<14>(image, UPSCALER_SIZING)? == STOCK_UPSCALER_SIZING, "unexpected upscaler render size selection");
    ensure!(*field::<10>(image, NATIVE_LOAD)? == STOCK_NATIVE_LOAD, "unexpected upscaler native scale load");
    ensure!(*field::<8>(image, SCALED_LOAD)? == STOCK_SCALED_LOAD, "unexpected upscaler scaled load");
    ensure!(*field::<4>(image, UPSCALER_SCALE)? == (2.0f32 / 3.0).to_le_bytes(), "unexpected upscaler scale");
    ensure!(
        f32::from_le_bytes(*field::<4>(image, TEMPORAL_SCALE)?) == 2.0 / 3.0,
        "unexpected temporal scene scale"
    );
    // Renderer 7 every time it is asked (the console check has run).
    *field::<8>(image, RENDERER_SELECTION)? = [0xb8, 7, 0, 0, 0, 0x90, 0x90, 0x90];
    // `mov eax, mode; mov [r14+0x90], eax; jmp scaled`.
    *field::<14>(image, UPSCALER_SIZING)? = [0xb8, mode.ffx_mode(), 0, 0, 0, 0x41, 0x89, 0x86, 0x90, 0, 0, 0, 0xeb, 0x0a];
    if mode != Mode::Quality {
        // The jump leaves the native branch unreached: its load's operand becomes a literal of ours, which
        // the scaled branch loads.
        let literal = NATIVE_LOAD + 4;
        *field::<4>(image, literal)? = mode.scale().to_le_bytes();
        let displacement = literal as i32 - (SCALED_LOAD as i32 + 8);
        *field::<4>(image, SCALED_LOAD + 4)? = displacement.to_le_bytes();
    }
    *field::<4>(image, TEMPORAL_SCALE)? = mode.scale().to_le_bytes();
    Ok(())
}

fn field<const N: usize>(image: &mut PreparedImage, rva: u32) -> Result<&mut [u8; N]> {
    let offset = image.info.rva_to_file_offset(rva).context("upscaler path field missing")? as usize;
    image
        .bytes
        .get_mut(offset..offset + N)
        .context("incomplete upscaler path field")?
        .try_into()
        .context("invalid upscaler path field length")
}
