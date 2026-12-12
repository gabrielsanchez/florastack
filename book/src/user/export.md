# Exporting, presets and preferences

## The Export tab

Every stack you make is an *output* of the project, kept until you remove it. The Export tab writes an output to a
file, with what goes with it. Pick the output in the list, check the settings, and press **Export…** to choose a
folder. The settings are the project's, saved with it, and a [preset](#presets) can carry them.

![The Export tab](../images/export.webp)

| Setting | Choices |
|---|---|
| **Format** | **TIFF** for editing; **PNG** for the web without loss; **JPEG** for sharing; **DNG** to develop the stack as a RAW file in a raw converter; **OpenEXR** for compositing, in 32-bit float |
| **Bit depth** | 16 bits keep smooth gradients through later editing; 8 bits are enough for a final picture; 32-bit float keeps every value and the extended range; 16-bit float (TIFF) keeps the extended range too, to about three significant digits, in a file about 2.5 times smaller than 32-bit float. Each format offers what it can hold |
| **Compression** | TIFF: Deflate or LZW (smaller, lossless) or none (opens everywhere). OpenEXR: ZIP, PIZ (noisy images) and others, all lossless, and half floats. DNG: lossless JPEG for 16-bit files and Deflate for 32-bit float ones, or none, and **Embed a preview** (on by default), a small picture at the front of the file that file browsers show without developing it. JPEG: quality (90 to 95 to keep, 75 to 85 for the web) and color detail |
| **Color profile** | **Keep the frames' profile** (the default: what they were shot or exported in), **sRGB** (the safest for sharing), or a wide gamut (**ProPhoto RGB** or **Rec. 2020**) that keeps saturated colors for editing |
| **Copy metadata from frame** | The camera, lens, exposure, date, place and keywords of that frame (counted from 1 in the frame list), in the file |
| **File name** | The name without its extension; `{project}`, `{name}` (the output's), `{method}`, `{frames}`, `{first}`, `{last}` (the first and last frames' file names), `{date}` and `{id}` are filled in |
| **Also export** | A depth-map output's **depth map** and **confidence map**, as 16-bit gray TIFFs beside it; the **aligned frames**, each warped onto the output's canvas, as 16-bit TIFFs in a folder of their own, for retouching in other programs, or with **In the output's format** in the format, depth, compression and profile set for the output |

A 32-bit float DNG holds white at 1 and needs a raw converter that reads DNG 1.4 or later. TIFF and DNG files are written a part at a time, so exporting takes little memory beyond the output itself; one whose samples could pass 4 GB is written as BigTIFF, which most current software reads but older software may not.

**Retain extended range** (float files only) keeps the values the pyramid pushed beyond black and white, before they
were brought back into range. The tab shows the size the export will take, and the name of the main file; an export
that would replace a file stops and says which, unless **Replace files that exist** is on. A compressed file's size
depends on the picture: the tab first shows a typical size, then, a moment later, one measured on a few crops of the
output written with the settings, usually within a fifth of what is written.

Every export also writes a JSON *sidecar* beside the image (`<file>.json`) that records the software version, every
setting and the inputs' hashes, from which `florastack-cli reproduce` makes the same image again.
[Scientific exports and annotations](scientific-exports.md) describes it, with the calibrated depth, the per-frame
contribution maps, the alignment CSV and the scale bars and labels of the tab's **Scientific outputs and
annotations** section; [3D reliefs and stereo](3d-stereo.md) the **3D model and stereo** section.

## Presets

A preset is a TOML file holding some of a project's settings, in four groups: **RAW develop**, **Alignment**,
**Stacking** and **Output**. The **Presets** menu applies one and saves the project's settings as one.

- **Built-in presets** start you off for common subjects: **Insect macro**, **Product shot**, **Landscape** and
  **Microscope**. Each one's tooltip says what it sets.
- **Apply a preset file…** applies a preset you saved or were given. Applying asks which of its groups to take, so you
  can take only a preset's output settings, for example.
- **Save as preset…** saves the project's settings. By default the file holds only what you changed from the defaults,
  so it layers over other settings when applied; **Every setting, the defaults too** saves all of them, for a preset
  that gives the same settings whatever the project had.

Presets layer: applying one changes only the settings it holds. A preset for your camera's RAW development and another
for your output format can be applied one after the other. The command-line tool takes a preset with `--preset FILE`,
or a built-in one as `--preset builtin:insect-macro` (`product-shot`, `landscape`, `microscope`).

A preset file looks like this; every key is optional:

```toml
[preset]
name = "Rail, 5x"
description = "Microscope objective on a rail: shift only, the pyramid with low grit."

[develop]
white_balance = "as-shot"

[align]
shift_x = true
shift_y = true
scale = false
rotation = false
framing = "common"

[stack.pyramid]
grit = 0.25

[output]
format = "tiff"
depth = "u16"
profile = "srgb"
```

The [engine commands](../reference/commands.md) `develop.set`, `align.set`, `stack.set` and `export.set` take the same
keys, and `develop.get`, `align.get`, `stack.get` and `export.get` show them all with their current values.

## Preferences

**File > Preferences…** (Ctrl+,) holds what belongs to this computer rather than to a project:

- **Memory**: how much memory stacking may use before it moves its work to disk; a quarter of the memory installed is
  suggested. [GPU, memory and the cache](performance.md) explains it.
- **Processing**: the GPU when it passes its test, the CPU only, or any GPU (software ones too, for testing); **Test the
  GPU** runs its self-test again, after a driver update for example.
- **Cache**: where temporary projects and stacking's work on disk go, how much each takes, after how many days
  unused a temporary project is offered for the trash and how much disk the temporary projects may take before the
  least recently used are (10 GiB by default, 0 for no limit), how much disk the frames warped for retouching may take in a
  project's cache (4 GiB by default; the least recently used go beyond it), and **Clean up**, which removes what
  crashed stacks left behind.
- **Autosave**: saves the project a few minutes after the first unsaved change (0 for never).
- **Appearance**: the theme (dark or light, also Ctrl+Shift+T) and the language, also in **View > Language**, which
  changes at once. **System default** follows your system's language (in the browser, the browser's) when FloraStack
  has it, and is in English otherwise. Besides English there are Spanish, Brazilian Portuguese, French, German and Japanese,
  each marked "beta" because no one who speaks it has reviewed the translation yet. This guide's introduction and user
  guide, and the help windows that "?" opens, are in all of them too (the language menu at the top of each page of
  the guide switches); the rest of the guide, the command-line tool and the details of errors are in English whatever the
  language. [Translating the app](../dev/translating.md) says how to correct a translation or add one.
- **Display profile**: how the viewer's colors are made for your monitor. **Automatic** uses the profile your system
  has for the display the window is on (Windows' display settings, macOS's ColorSync, or a color manager such as
  colord on Linux under X11), and looks again when you move the window to another display; **sRGB** ignores it; and
  **Profile file** uses an ICC file you pick, such as one your calibration software made, on every display. A profile
  that is missing or can't be used falls back to sRGB, and the dialog says why. Where the system converts colors for
  the display itself (Windows' automatic color management, or HDR), the viewer sends sRGB and leaves the conversion to
  it, so that it never happens twice. Only the viewer is color-managed this way: exported files are not affected.

FloraStack sends nothing anywhere: no telemetry, no usage statistics, no crash reports, no update checks.
