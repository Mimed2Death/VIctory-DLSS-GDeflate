# VIctory-DLSS-GDeflate

A VIctory fork, a compatibility layer that runs an Xbox Series title natively on Windows from files
**you** supply, that combines several forks: [Scarlett Fox](https://github.com/Op-lite/victory-scarlett/tree/scarlett-fox)
as the base, foxhound's NVIDIA DLSS 4.5 and DLSS Frame Generation (2x to 6x) through Streamline,
Neptune's stats overlay, Neptune-GDeflate's GPU decompression and the newer cool_fox's unlocked frame
rate and mouse look, on the Series X profile.

**This repository contains no game files, code or assets, and none of NVIDIA's or Microsoft's files.**
You need your own copy of the title (build v1.0.2.1). It is not affiliated with or endorsed by the
title's developer or publisher, nor by NVIDIA.

## Where it stands

Measured on one PC: Ryzen 7 9800X3D, RTX 5090, 64 GB RAM, Windows 11. Series X profile, 1440p scene to a
4K output, prison prologue and the yard.

| Build, same PC | Rendered fps in the world |
|---|---|
| cool_fox (Series S) | ~12 |
| Neptune + GDeflate | ~10 |
| Scarlett Fox | 21-26 |
| **This fork**, DLSS preset L | 20-25 rendered; **80-100 shown** with Frame Generation 4x |

The CPU is the limit (the thread that hands each frame to the card); the GPU is mostly idle. Frame
Generation makes motion smoother, but the game still responds at the rendered rate.

Known issues: the first session of a new build stutters while the driver makes pipelines; Frame
Generation only runs while the game window has the focus and pauses on screens that do not upscale;
about 200 of the title's shaders do not translate yet.

## What it combines

- **DLSS and DLSS Frame Generation through NVIDIA Streamline** (foxhound's integration, ported onto
  Scarlett Fox): the Series X image is patched onto the title's FidelityFX path and DLSS takes its
  upscale. Model and mode are selectable (preset L by default); Frame Generation from 2x to 6x
  (`VICTORY_FRAMEGEN_FRAMES`, held to what the GPU reports).
- **Stats overlay** (Neptune's, top left, F10 hides it) with rendered and generated frame rates counted
  separately (the generated count comes from DLSS Frame Generation itself).
- **GPU GDeflate** (Neptune-GDeflate's bridge, ported): optional, from a pack you build yourself (below).
- **From the newer cool_fox:** the frame-rate patch (the title's 30 fps limit lifted), mouse look and a
  key-bindings file, a FidelityFX redirect for OptiScaler, and smaller fixes.
- **`Play.ps1`**: one launcher for all of it.

## Setup

You need Windows 10/11 x64, an AVX2 CPU, an NVIDIA RTX card (Frame Generation: RTX 40 or newer, more than
2x: RTX 50; hardware-accelerated GPU scheduling on), [Rust](https://rustup.rs), the Visual Studio C++
build tools with a Windows SDK, and your own dump.

```powershell
cargo build --profile diag -p victory --features diagnostics --locked
```

**DLSS:** download NVIDIA's Streamline SDK from
[NVIDIA-RTX/Streamline releases](https://github.com/NVIDIA-RTX/Streamline/releases) (tested:
`streamline-sdk-v2.14.16.zip`, DLSS 310.9.16) and unpack it so that `streamline-sdk\bin\x64\sl.interposer.dll`
sits in this folder, or pass `-StreamlineDir`.

The first start translates the title's shaders (a few minutes, once per build).

## The command that worked best

DLSS preset L, Frame Generation 4x, GPU GDeflate, frame rate unlocked, memory hooks on (all but the
first three are the defaults):

```powershell
.\Play.ps1 -Game 'D:\Games\MyDump' -Dlss -FrameGen -FgFrames 3 `
  -GDeflatePack 'D:\GDeflate\textures.gdeflate' -GDeflateBridge 'D:\GDeflate\bridge'
```

`-Game` is remembered after the first start. Without a GDeflate pack, leave out the last line: everything
else works the same.

| Option | What |
|---|---|
| `-Dlss` | DLSS in place of the title's upscaler |
| `-FrameGen -FgFrames 1..5` | DLSS Frame Generation, 2x to 6x (more than 2x needs an RTX 50) |
| `-DlssPreset L\|M\|K\|auto` | DLSS model (L and M are DLSS 4.5) |
| `-Quality native\|quality\|balanced\|performance\|ultra` | scene size (quality: 2560x1440 at 4K) |
| `-Fps N` | frame-rate cap (default unlocked; `-1`: the title's 30) |
| `-GDeflatePack <file>`, `-GDeflateBridge <folder>` | GPU GDeflate (below) |
| `-OptiScaler` | DLSS/XeSS/FSR through [OptiScaler](https://github.com/OptiScaler/OptiScaler) instead (put it in `OptiScaler\`) |
| `-Extra @{...}` | any other `VICTORY_*` setting |

## GPU GDeflate (optional)

The title's texture archives can be repacked into a GDeflate pack that DirectStorage decodes on the GPU.
Your dump is only read, never changed.

**Disk space:** with a 209 GB dump, the finished pack is **about 54 GB**, and the conversion needs
**about 104 GB free** at its peak (52 GB of intermediate sidecar files plus the pack). Once the pack is
verified the sidecars can be deleted, leaving **about 54 GB** on top of the dump.

**What you get:** it is modest. On the RTX 5090 the pack served about 33,000 reads (2.5 GB) in a few minutes of play; the
rest falls back to the CPU (archives the pack does not cover, and BCPack textures). Measured on cool_fox it
took the world from about 12 to 15 fps with fewer hitches; on this fork it gives steadier frames while
the world streams in. It is optional: everything else works without it.

**Making the pack**, with the tools from [dudegio/Neptune-GDeflate](https://github.com/dudegio/Neptune-GDeflate)
(`tools/gdeflate`, x64 Python 3.10+):

1. Build the bridge (`fx1-storage.dll`, `fx1_bc.dll`) and get DirectStorage 1.3.0's `dstorage.dll` and
   `dstoragecore.dll`, as Neptune-GDeflate's `docs/setup-and-tuning.md` describes, into one folder (`$Bridge`).
2. Convert, publish and verify in three steps (its all-in-one `convert-indexed.py` stops at the first
   BCPack texture it cannot repack; run separately, those are skipped and the rest is packed):

```powershell
$Dump = 'D:\Games\MyDump'; $Work = 'D:\GDeflate'; $Bridge = 'D:\GDeflate\bridge'
python -B tools/gdeflate/repack.py --root $Dump --output "$Work\sidecars" --sdk $Bridge --bc "$Bridge\fx1_bc.dll" --compression-level fastest
python -B tools/gdeflate/publish.py --root $Dump --sidecars "$Work\sidecars" --out "$Work\textures.gdeflate"
Copy-Item "$Bridge\*.dll" $Work      # verify-pack.py wants the bridge beside the pack
python -B tools/gdeflate/verify-pack.py --root $Dump --sidecars "$Work\sidecars" --pack "$Work\textures.gdeflate"
```

Stop if verification reports errors. Then delete `$Work\sidecars` and start with
`-GDeflatePack "$Work\textures.gdeflate" -GDeflateBridge $Bridge`. The log line `gdeflate: bridge loaded` and
the `gdeflate: delivered=...` lines every 30 s show it working.

## Credits

Code in this repository comes from:

- **[Op-lite/victory-scarlett](https://github.com/Op-lite/victory-scarlett)**, branch `scarlett-fox`: the
  base of this fork (its own README is kept in [docs/README-scarlett-fox.md](docs/README-scarlett-fox.md)).
- **codec-d/cool_fox** (no longer public; mirror [Yoshi-233/cool_fox](https://github.com/Yoshi-233/cool_fox)):
  Scarlett Fox's base, and the newer cool_fox features listed above.
- **readmet3xt-lab/foxhound** (no longer public; its history is kept in
  [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)): the Streamline DLSS and
  Frame Generation integration and the FidelityFX interpose.
- **[DexNom/VIctory](https://github.com/DexNom/VIctory)**: the patch onto the title's FidelityFX path
  (through foxhound), ray-tracing fixes, cube gradients, sparse textures.
- **Neptune** by Traffic and zm0kie ([zm0kiemedia/Neptune_VI](https://github.com/zm0kiemedia/Neptune_VI)): the
  stats overlay, and the FidelityFX redirect (through cool_fox).
- **[dudegio/Neptune-GDeflate](https://github.com/dudegio/Neptune-GDeflate)**, GDeflate integration by
  SomewhereHigh: the GDeflate bridge interface and the pack tools.
- **[avatarmanz/VIctory-7900XTX](https://github.com/avatarmanz/VIctory-7900XTX)**: cool_fox's base (threads,
  write relay, card fills, copy queue, texture read-back).
- **[fxceless/victory-fork](https://github.com/fxceless/victory-fork)** and the people whose pull requests it
  carries, including 927 (faces) and 1189 (Series S interface plane).
- **[Marvisak/VIctory](https://github.com/Marvisak/VIctory)**: the loader, runtime services, Direct3D 12 back
  end and shader recompiler under all of it.
- Through those forks: [Belobug/VIctory-Belobug-AMD](https://github.com/Belobug/VIctory-Belobug-AMD),
  [FQY55kai/ZJOU-VICTORY](https://github.com/FQY55kai/ZJOU-VICTORY),
  [myokex/victory-amd](https://github.com/myokex/victory-amd), Geckomacabre and cxy0072019-sketch.

Studied or tested, no code taken: [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA),
[ZigZagBoi1/ScarlettPort](https://github.com/ZigZagBoi1/ScarlettPort), the victory-scarlett 3070 fork, and
[xcl](https://github.com/ivall/xcl).

Used at run time, not included: [NVIDIA Streamline](https://github.com/NVIDIA-RTX/Streamline) (NVIDIA RTX SDK
licence), [Microsoft DirectStorage](https://www.nuget.org/packages/Microsoft.Direct3D.DirectStorage/1.3.0),
[OptiScaler](https://github.com/OptiScaler/OptiScaler).

This fork's changes were made with [Claude Code](https://claude.com/claude-code).

## License

GPL-3.0-or-later, as VIctory. See [LICENSE](LICENSE) and [docs/asset-policy.md](docs/asset-policy.md).
