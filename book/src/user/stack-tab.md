# The Stack tab

The Stack tab, on the right of the desktop app's window, takes a stack of photos from frames to finished image in three steps: add the frames, align them, and stack them. Its settings are always on screen; the ones most stacks never need are under **Advanced**. Every setting has a tooltip, and its **?** opens its section of this page in a window, from the copy of this guide that comes with the app, so it needs no network and matches the version you run.

Changing a stacking setting renders a quarter-size preview once the frames are aligned: the first in a few seconds, while the frames are read, and the next ones in under a second, from the reduced frames FloraStack keeps. A full-size stack runs in the background: you can keep changing settings and previewing while it runs, and each stack you make is kept in the outputs list.

## Workflow

1. **Frames.** Drop photos or a folder of them on the window, or use **Add frames**. RAW files, DNG, TIFF, JPEG and PNG work.
2. **Align.** Alignment finds how each frame moved, turned and changed scale against its neighbor, and corrects it. Each frame in the list then shows how well it matched (from 0 to 1, with a bar), whether it is the master frame the others are aligned to, and whether it was rejected; its tooltip gives the correction. Frames flagged as out of focus, moved or past a limit are worth a look: untick a frame to leave it out, and align again after changing which frames are in. Alignment is optional: untick **Align frames** to stack the frames as shot ([Skipping alignment](#skipping-alignment)).
3. **Stack.** **Preview** shows a quarter-size version; **Stack frames** makes the full-size output. With the depth-map method, the contrast threshold comes first.

## Method

- **Pyramid** picks the sharpest detail scale by scale. It is the best all-rounder, and the best where near and far detail overlap, such as hair, bristles and antennae. It can raise contrast and noise a little.
- **Depth map** takes each pixel from the frame where it is sharpest. Colors and smooth backgrounds stay exactly as shot, but edges between near and far parts can show halos. It asks for its [contrast threshold](#contrast-threshold) before stacking.
- **Weighted average** blends every frame, each weighted by its sharpness: fast and smooth, but softer than the others.
- **Wavelet** picks the sharpest detail scale by scale, like the pyramid, and keeps a little more of the finest detail, with about as much noise. It stacks on the CPU only and takes several times as long as the pyramid, so it suits a final stack more than trying settings.
- **Both** makes a pyramid output and a depth-map output from the same frames, to compare them, or to retouch one from the other later. Its previews show the two methods compared, split or side by side as the outputs' comparison is set; changing a setting of one method previews that method again.

## Radius

How large an area, in pixels of the full-size frames, sharpness is measured over (weighted average and depth map). A larger radius ignores noise but blurs the boundary between frames; a smaller one follows fine detail such as thin hairs. Raise it when noise is mistaken for detail. The pyramid and wavelet methods have no radius.

## Smoothing

How gradually the result moves from one frame to the next, in pixels. Raise it to hide seams and halos where the sharp frame changes; lower it when fine detail looks smeared. The pyramid and wavelet methods have no smoothing.

## Skipping alignment

**Align frames**, on by default, aligns the frames before they are stacked. Untick it to stack them as shot, when they need no alignment:

- frames already aligned by other software, or exported aligned from a previous stack;
- frames shot with a camera and subject that didn't move, through a lens that doesn't breathe (whose magnification doesn't change as it focuses), such as a microscope's focus stage.

With alignment off, **Align** becomes **Check frames**: it reads every frame, to check that they all have the same size and to make the filmstrip's previews, but corrects nothing: no shift, scale, rotation, brightness or color, and no frame is flagged or rejected. You don't have to press it: **Preview** and **Stack frames** check the frames first when they need to. The processing order, the master frame, the framing and the dust and hot pixel mask still apply; the corrections and their limits under **Alignment** and **Advanced** don't, and are greyed out.

Frames that needed aligning come out blurred, doubled or fringed at the edges when stacked as shot: tick **Align frames** again and stack again. Turning it on or off needs a new alignment, which the tab says. A preset can turn alignment off too (`[align]` `enabled = false`), for [batch runs and watch folders](batch-and-watch.md).

## Alignment

Which corrections alignment makes:

- **Shift**: frames that moved sideways or up and down. Leave it on unless the camera was locked off and nothing could move.
- **Scale**: the change of magnification as focus moves (focus breathing) or as a rail moves the camera. Leave it on for most stacks.
- **Rotation**: frames that turned slightly. Turn it off for stacks on a rail, which can't rotate, to make alignment faster and steadier.
- **Brightness**: matches each frame's brightness to the master's, for flickering lights or drifting exposure.
- **White balance**: matches each frame's color to the master's with a gain per color channel, for JPEGs shot with automatic white balance or light that changes color (a cloud, mixed daylight and lamps). It changes the color, not the brightness, which **Brightness** matches. Off by default; a frame's tooltip in the frame list shows its gains.

Changing these needs a new alignment: the tab says so, and **Align** runs it again. It says so too when the develop settings or the dust and hot pixel mask changed since the frames were aligned, or when frames were added, enabled or moved. A stack made before aligning again uses the alignment as it is.

When frames aren't in the order of their magnification, the tab says how many and offers **Sort by scale**: focusing changes the magnification steadily, so a frame out of that order is out of the order of focus. Some cameras' focus stacking modes shoot the frame at the focus point first and then from the nearest to the farthest, which leaves the first frame out of place. Sorting puts the frames in order and aligns them again, as one undo step; having just aligned them, it reads each frame once.

## Framing

The output's field of view, which applies when stacking (no new alignment needed):

- **Narrow** crops to the field of view of the stack's narrow end, so that every frame covers every pixel. The safe default.
- **Wide** keeps the widest field of view; its edges come from fewer frames, and parts no frame covers are transparent.
- **Common** crops to what every frame covers once aligned.

## Contrast threshold

The depth-map method follows each pixel's sharpest frame only where that frame stands out clearly. In smooth or blurred areas, such as an out-of-focus background, no frame does, and following noise there makes blotches. Below the contrast threshold, a pixel's depth is filled from the confident pixels around it instead.

When you stack by depth map, the tab shows the threshold first, over a quarter-size preview of the depth-map stack in its colors: areas in **black** are below it. Raise the threshold until noise and smooth background turn black while the subject's detail stays visible, then press **Continue**.

- **Automatic** picks a threshold from the image.
- **Percentile** fills at least that share of the image.
- **Level** sets the contrast directly, for repeating a threshold across stacks.

The first picture takes as long as a quarter-size preview, since every frame is read (less after a depth-map preview); after that the picture follows the slider at once. Its colors stay those of the first picture's threshold, which differ from the stack's mostly where the picture is black.

## Grit

The finest detail of the pyramid and wavelet methods can come from the single sharpest frame or from a blend of the sharpest ones. Grit sets how much they blend: raise it to reduce speckled noise in smooth areas; lower it for crisper fine texture. 0 turns the blend off and picks the sharpest frame, as the coarser levels do.

## Range limit

Keeps each pixel of a pyramid or wavelet stack within the brightness its frames have there, which stops the halos and overshoot the method can otherwise make around edges. Lower it only to let local contrast rise.

## Levels

How many detail scales the pyramid or the wavelet method has; 0 chooses from the image's size. It rarely needs changing.

## Tone

What happens to the few values the pyramid or the wavelet method pushes beyond white or black: **Compress** brings them back smoothly, **Clip** cuts them off, and **Keep** leaves them, for editing later in a 32-bit file.

## Decisions

Whether the pyramid picks the sharpest detail once for all colors (**By luminance**, the default) or for each color channel on its own (**By channel**), which can help with color fringes but may shift colors.

## Noise floor

How noisy the frames are, in percent of white, for the wavelet method. The method compares each frame's detail with this noise at the frame's brightness, so that in a dark place only the sharp frame shows dark, the lighter, out-of-focus frames' noise doesn't win and show as colored speckle. Where a frame's finest detail is no stronger than this noise, that place blends the frames evenly instead of taking the noisiest one, which keeps flat areas smooth (with **Grit** above 0). The default, 0.4, suits camera JPEGs at low ISO; raise it (to 1 or more) for high-ISO frames whose flat areas look grainy, and lower it, or set 0 to turn it off, when fine texture looks softened. The preview divides it by four, as a quarter-size frame has about a quarter of the noise.

## Window

How many pixels across the wavelet method measures detail over before it picks a frame: **3 px** (the default) follows fine detail most closely, and **5 px** ignores more noise but can take a thin hair from a frame where it is a little soft.

## Coarse tones

Where the wavelet method takes the broad tones, below the finest detail, from:

- **From sharp frames** (the default) takes them from the frames in focus at each place, so a dark spot that only the sharp frames show stays as dark as they show it.
- **Average** takes the average of every frame. Smooth, but dark objects that only the sharp frames show dark come out lighter, as the blurred frames' mean.
- **Most chosen frame** takes them from the frame picked most often at each place. Dark objects stay dark, but smooth backgrounds can show blotches where the choice changes.

## Filter

The wavelet the method splits frames with. **Bior 2.2** (the default) is symmetric, so detail stays where it was measured; **Daubechies 2** is there to compare.

## Consistency

Replaces a frame picked at a single place, as noise does, by the frame chosen around it, at every scale (the wavelet method). Leave it on; off, smooth areas gain speckle.

## Power

How strongly the sharpest frame wins in the weighted average. Raise it for a crisper result, lower it for a smoother one.

## Refine

After aligning each frame to its neighbor, align it again directly against the master frame, so that small errors don't add up along a long stack. It helps shallow stacks of similar frames most; deep stacks, whose far frames share little detail with the master, keep their chained alignment. A frame that doesn't match its neighbor well enough, and would be rejected, is aligned to the master instead when it matches that.

## Limits

How far alignment may move (in percent of the frame), scale (in percent) or turn (in degrees) a frame relative to the master. A frame that would go beyond a limit is flagged, and rejected when **Reject failed frames** is on. Raise a limit when good frames are flagged for reaching it.

## Match score

How well a frame must match its neighbor to count as aligned, from 0 to 1. Neighbors in a good stack score above 0.9. Lower it for difficult stacks with little detail.

## Reject

With **Reject failed frames** on, frames whose alignment failed or reached a limit are left out of the stack. Off, they are only flagged.

## Resolution

The longer side, in pixels, that frames are reduced to for alignment. Alignment is sub-pixel at that size already, so higher values cost time for little gain.

## Order

By default the stack is processed from its end with the narrower field of view, so that every frame covers the output. **Reverse the order** processes it from the other end. Changing the order alone needs no new alignment: **Align** then orders the aligned stack again, without reading the frames.

The frame the stack is processed from is also the master, which the others are aligned to: they are matched to its brightness and color, and the **wide** and **common** framings use its pixels. To choose the master yourself, right-click a frame in the frame list and choose **Make master**; the frame list marks the master. An aligned stack is rebased onto the new master without reading the frames, and later alignments keep your choice while the frame is enabled and aligns. Choose **Let the stack choose the master** on that frame to go back. **Narrow** framing keeps the narrow end's field of view whichever frame is the master.

## Out of focus

Frames with less in-focus detail than this share are flagged as out of focus: typically the blurred frames at the start and end of a stack, which add nothing but blur. They are only flagged; untick them to leave them out.

## Motion

Frames in which part of the subject moved at least this many pixels against the frame before are flagged as moved. Only movement where the frame is in focus counts: a blurred foreground or background changes shape as the focus moves, and the stack takes those parts from other frames anyway. Play the [filmstrip](#filmstrip) to see what moved. Blurred highlights (round discs of light) can still pass for movement, since they grow and shift with the focus.

## Defects

**Detect dust and hot pixels** finds the specks that stay at the same place on the sensor in every frame and paints them out before aligning. Off by default: check a detected mask before relying on it.

## Filmstrip

Drag up and down over the thumbnails in the frame list to play the stack frame by frame in the viewer, or press **Play**. Frames play aligned by default, so that whatever still moves is the subject: an insect's leg, a leaf in the wind. **As shot** plays them before alignment. Press Escape to return to the viewer.

The thumbnails are small, so movement of a few pixels doesn't show in them. Zoom the viewer onto the place to check, on a frame, the preview or an output, and press **Crop at 100%**: FloraStack reads every frame at full size and crops that region, aligned, and the filmstrip then plays the crops at 100% (**100% crop**). It takes about as long as reading the frames once; the crops play as they come. Untick **100% crop** to play the thumbnails again, and press **Crop at 100%** again for another region.

## Outputs

Every stack is kept in the outputs list with its method and main parameters; the full parameters are in its tooltip. Click an output to view it. Tick **Compare** on two outputs to compare them, either with a **Split** line that you drag across the view, or **Side by side**, with zoom and pan shared. Outputs stacked with different framings, or cropped differently, line up by what they show, not by their pixels; one rotated or mirrored against the other doesn't line up. Outputs with retouch strokes or adjustments are shown, alone or compared, as they will be written: with them.
