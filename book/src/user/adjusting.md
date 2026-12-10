# Adjusting the image

Once an output is stacked and retouched, the Adjust tab finishes it: it rotates, mirrors, straightens and crops the
image, and sets tone, color and detail for the whole of it, and the same within masks, regions such as the subject, which an AI model outlines from a click, the background, a part
of the subject at some depth, a gradient,
an ellipse or brush strokes. Adjustments are non-destructive: they are settings kept with the output in the project, the
output itself never changes, and every change is one undo step. Exports write the output with its adjustments, after
its retouch strokes and before its annotations.

## A first adjustment

1. **Open the output.** Open the **Adjust** tab: it opens the output selected in the outputs list, or the newest, and
   shows it with its adjustments. **Output** picks another one.
2. **Set the whole image.** The sliders under **Light**, **Color** and **Detail** adjust the whole image. The view
   follows as you drag, with a quick preview while the slider moves and a full one when you let go. A slider's whole
   drag is one undo step. To look closer, zoom with the mouse wheel (or a pinch), and pan with the middle or right
   button (or Space and the left button), as in the Retouch tab; a double click fits the output in the view again.
   Zoomed in, only the part in view is rendered, at the zoom's size, so sharpening and noise reduction show as they
   will be written.
3. **Add a mask.** **Add mask** adds a mask of one shape (below) and selects it. The panel then shows the mask: its
   shapes, their settings, and its own sliders under **Mask adjustments**, which apply only where the mask selects.
   **Show mask** tints the selected mask's region red.
4. **Compare.** **Before** shows the output as it was stacked, without its adjustments or its crop.
5. **Undo.** Ctrl+Z (⌘Z on macOS) undoes the last change, a slider's drag, a mask added or removed, a handle moved or
   a brush stroke. **Reset all** removes every adjustment and mask of the output, its crop and rotation included, as
   one step.

## Crop and rotate

**Crop & rotate**, at the top of the panel, changes what part of the output is kept and which way up it is. Like every
adjustment, it changes no pixel of the output itself: a crop can be widened again at any time.

- **Rotate left** and **Rotate right** turn the image by a quarter turn, and **Mirror horizontally** and **Mirror
  vertically** swap its sides. They copy pixels as they are, so nothing is lost however often you use them, and a crop
  turns with the image.
- **Straighten** turns the image by up to 45° either way, clockwise when higher. The image keeps the largest part that
  has no empty corners. This resamples the image once, however often you change the angle.
- **Crop** shows the whole image with a frame on it. Drag the frame's corners and sides to size it, or inside it to move
  it; what it leaves out is darkened, and the lines mark its thirds. **Ratio** keeps the frame's shape: **Original**,
  **1 : 1**, **5 : 4**, **4 : 3**, **3 : 2** or **16 : 9** (upright when the crop is taller than wide), or **Free**.
  **Done**, Enter or Escape shows the cropped image, and **Reset crop** keeps the whole image again, not straightened.

Masks stay on what they select: painting, sampling a color and dragging handles work on the image as you see it, turned
and cropped or not.

Exports are written as the tab shows the output, and what is written beside it is turned and cropped the same way, so
that everything still lines up: depth, confidence and contribution maps, aligned frames, 3D reliefs and stereo pairs.
Maps keep their measured values, even straightened. A scale bar keeps its calibration, and goes to a corner of the
cropped image. The Retouch tab shows the whole output, as it was stacked.

## The sliders

| Group | Slider | What it does |
|---|---|---|
| Light | **Exposure** | Brightness in stops: +1 is twice as bright. |
| | **Contrast** | Spreads the tones apart around middle gray, or draws them together. |
| | **Highlights**, **Shadows** | The bright and the dark tones' brightness: lower highlights bring back detail in them, higher shadows open them up. |
| | **Whites**, **Blacks** | The white and the black points. |
| Color | **Temperature**, **Tint** | White balance, from the output as stacked: warmer or cooler, magenta or green. |
| | **Vibrance** | Saturation that spares colors already saturated. The whole image only. |
| | **Saturation** | Every color alike; the lowest is black and white. |
| Detail | **Texture** | Contrast of fine detail and surface texture. |
| | **Clarity** | Contrast of mid-sized detail: punch, or softness. |
| | **Dehaze** | Removes haze, or adds it. |
| | **Sharpening** | With its **Radius**, **Detail** and **Masking**, which limits it to edges. |
| | **Noise reduction** | Luminance noise, with its **Detail**; and **Color noise**. |

A mask's own sliders are the same, without vibrance, with **Sharpness** and **Noise** for detail, and with an
**Amount**, how strongly the mask applies them.

## Masks and their shapes

A mask is made of one or more shapes. The first one's region is the mask's; **Add shape** adds another, which is
added to it, subtracted from it or intersected with it (**Add**, **Subtract**, **Intersect**). **Invert** selects what
a shape, or the whole mask, leaves out. **Refine edges** makes the mask's edges follow the image's, which a subject or
a brushed mask needs most.

- **Subject (AI)** and **Background (AI)**: click the subject on the image, and the AI model (Meta's SAM 3) outlines
  it; click again to add a part it missed, Alt-click to leave out one it took. Background is the same selection,
  inverted. The selection is kept with the mask, so previews and exports never need the model again. It needs the model
  (below); the first selection on an output loads the model and reads the image, which can take a minute on a
  computer without a supported GPU, and each one after takes about a second.
- **Described (AI)**: type what to select, a short noun phrase such as *insect*, *flower* or *the red berries*, and
  the model selects everything it names.
- **Sharp areas** and **Soft areas**: where the stack has fine detail, and where it hasn't, found without a model. A
  focus stack brings everything its frames had in focus into one sharp image and leaves the rest as soft as the frames
  saw it, so these separate a subject from a blurred background well. They can't when the subject stands on a surface
  that was in focus too, a textured floor or a leaf, which they take in; and they leave out a smooth part of the
  subject wider than about a hundredth of the image, a shiny shell or a wing's clear membrane, which has no fine
  detail to find. Use Subject (AI) there.
- **Depth range**: the part of the sharp areas in focus in a range of the stack's frames, **From** 0, the first frame, **To**
  1, the last (the nearest and the farthest, or the other way round, as the stack was shot), fading over **Feather**.
  It needs the stack's depth map: a depth-map output has its own; for the other methods, **Map the depth** measures the
  frames' focus once, at a quarter of their size, and keeps the map with the output (adding a depth range does it for
  you). An output's masks can select at most five different depth ranges.
- **Linear gradient**: full effect before its first handle, fading to none at its second; drag the handles on the
  image.
- **Radial gradient**: an ellipse, with handles for its center and its two radii, and its **Feather** and **Angle**.
- **Brush**: drag on the image to paint, with the brush's **Size**, **Feather** and **Flow**; **Erase** takes away what
  earlier strokes painted. Each stroke is one undo step.
- **Luminance range**: the tones from **Darkest** to **Brightest**, in stops: 0 is eight stops below white, 1 white
  (at 1, everything brighter too).
- **Color range**: the colors close to the ones sampled: **Pick a color**, then click the image; up to 16 samples, with
  a **Tolerance**.
- **Whole image**: everything, for adjustments that should come after other masks.

## Installing the AI model

FloraStack doesn't include the AI model, and can't download it for you: its maker, Meta, asks each person to accept
its license (the [SAM License](https://github.com/facebookresearch/sam3/blob/main/LICENSE), not an open-source one)
on Hugging Face before downloading it. Once:

1. Open [facebook/sam3 on Hugging Face](https://huggingface.co/facebook/sam3), sign in, and accept the license.
2. From its **Files** tab, download `model.safetensors` (3.4 GB), `vocab.json` and `merges.txt` into one folder.
3. In the Adjust tab, add a Subject (AI) mask and press **Choose the model's folder…**. FloraStack checks the files
   (that the weights are the official ones, which takes a moment over 3.4 GB) and remembers the folder; the files stay
   where they are.

The model takes about 3.5 GB of memory while an output is open for adjusting, and lets it go when you close the
project. On a Mac it runs on the GPU; elsewhere on the CPU. AI selections aren't available in the browser version,
though selections made on the desktop show there.

## Scripting

Every change goes through the engine's `adjust.*` commands (the [command reference](../reference/commands.md)), so
scripts, the control channel and MCP clients adjust outputs as the tab does: `adjust.set` takes all the settings at
once, `adjust.rotate`, `adjust.mirror` and `adjust.crop` turn and crop, `adjust.addMask`, `adjust.setMask`, `adjust.removeMask`, `adjust.moveMask` and `adjust.stroke` change masks,
`adjust.select` and `adjust.describe` make AI selections (`adjust.setModel` names the model's folder), and
`output.save` or `export.run` write the result. The adjustments are part of an export's reproducibility sidecar, so
`export.reproduce` writes the same file again.
