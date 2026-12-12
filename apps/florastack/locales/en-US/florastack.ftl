# The desktop app's English strings (Project Fluent: https://projectfluent.org/). Every key here is used by the code,
# and every key the code uses is here: a test in src/i18n.rs checks both. A translation copies this file to
# locales/<language>/florastack.ftl and gets a row in LANGUAGES (book/src/dev/translating.md); it may also override a
# command's title, summary and help from the engine's registry with `command-<name>-title`, `command-<name>-summary`
# and `command-<name>-help`, the name's dot written as a hyphen.

untitled = Untitled
title-unsaved = { $name } (unsaved)

## Menus

menu-file = File
menu-edit = Edit
menu-stack = Stack
menu-view = View
# In a translation, keep "Language" beside your language's word for it, so that someone who can't read the UI finds it.
menu-language = Language
menu-help = Help
menu-recent = Recent projects
menu-recent-none = No recent projects
menu-about = About { $name }

## Actions: menu items, the command palette and Help > Shortcuts

action-new = New project
action-open = Open project…
action-add-frames = Add frames…
action-import-stacks = Import stacks from a folder…
# In the browser, which can't open folders: the files picked are split into stacks.
action-import-stacks-web = Import stacks from files…
action-save = Save
action-save-as = Save as…
action-close = Close project
action-quit = Quit
action-undo = Undo
action-undo-named = Undo { $what }
action-redo = Redo
action-redo-named = Redo { $what }
action-palette = Command palette…
action-align = Align frames
action-preview = Preview stack
action-stack = Stack frames
action-cancel-jobs = Cancel running jobs
action-zoom-fit = Fit to window
action-zoom-100 = Zoom to 100%
action-zoom-200 = Zoom to 200%
action-zoom-in = Zoom in
action-zoom-out = Zoom out
action-next-frame = Next frame
action-previous-frame = Previous frame
action-remove-frame = Remove frame
action-toggle-theme = Switch between dark and light
action-shortcuts = Keyboard shortcuts
action-preferences = Preferences…
action-brush-smaller = Smaller brush
action-brush-larger = Larger brush

## Workflow tabs

tab-stack = Stack
tab-retouch = Retouch
tab-adjust = Adjust
tab-export = Export
tab-batch = Batch
tab-capture = Capture
capture-workflow = Use in-camera focus bracketing or a tethering app saving each photo into a watched folder. Running stacks appear in the viewer.
capture-windows = Built-in camera control uses libgphoto2 on Linux/macOS; on Windows use the camera maker's tethering app.
capture-help = Capture workflow and device setup
capture-input = Watched capture folder
capture-output = Results folder
capture-preset = Preset file or builtin:id
capture-choose-preset = Choose a built-in preset
capture-watch = Watch folder and stack
capture-calculator = Diffraction step calculator
capture-magnification = Magnification (image / object)
capture-aperture = Marked aperture (f-number)
capture-pitch = Sensor pixel pitch (µm)
capture-calculate = Calculate step
capture-use-step = Use recommended rail spacing
capture-rail = Serial rail
capture-port = Serial port
capture-baud = Baud rate
capture-arduino = DIY Arduino line protocol
capture-marlin = Marlin G-code (X axis)
capture-zaber = Zaber ASCII (unavailable)
capture-calibration = Micrometers per controller step
capture-travel = Travel limit from zero (µm)
capture-zero = Establish a safe physical zero before connecting. A stop requires reconnecting at a known zero.
capture-connect-rail = Connect rail
capture-disconnect-rail = Disconnect rail
capture-jog = Move rail by step
capture-camera = Camera and lens
capture-focus-note = Disable continuous autofocus and do not touch the focus ring. Reset marks after any uncertain movement. Lens pulses have no calibrated physical spacing.
capture-connect-camera = Connect camera
capture-disconnect-camera = Disconnect camera
capture-live-view = Refresh live view
capture-near = Focus one pulse nearer
capture-far = Focus one pulse farther
capture-mark-near = Mark near point
capture-mark-far = Mark far point
capture-invalidate = Reset lens marks
capture-frames = Photos (including both lens endpoints)
capture-step = Rail spacing (µm, signed)
capture-settle = Settle after movement (ms)
capture-timeout = External frame timeout (ms)
capture-lens = Bracket between lens marks
capture-controller = Controller shutter and tethered file
capture-external = Wait for an external photo at each position
capture-built-in = Built-in camera capture
capture-start = Capture sequence and stack
capture-stop = Stop capture
capture-progress = Frames stacked: { $frames }
capture-preset-insect = Insect macro
capture-preset-product = Product shot
capture-preset-landscape = Landscape
capture-preset-microscope = Microscope

## Jobs

job-cancel = Cancel
job-cancelling = Cancelling…
job-eta = { $stage }, { $time } left

## Status line

notice-dismiss = Dismiss
notice-saved-as = Saved as { $path }
notice-no-stacks = No stacks found in that folder.
notice-no-stacks-web = No stacks found among those files.
notice-exported = Exported { $count ->
    [one] one file
   *[other] { $count } files
} to { $folder }
notice-downloaded = Downloaded { $count ->
    [one] one file
   *[other] { $count } files
}
web-files-too-large = These files take { $size } GB, and the page already holds { $held } GB: a browser page can hold { $limit } GB of files. Add fewer or smaller frames (JPEG rather than TIFF, say), or stack them in the desktop app.
device-gpu = GPU: { $name }
device-cpu = CPU

## Frame list

frames-heading = Frames
frames-empty = Drop frames or a folder here, or add them:
frames-empty-web = Drop frames here, or add them:
frames-enabled = Use this frame in stacks
frames-check = { $missing ->
    [0] { $changed ->
        [one] One frame's file changed since it was added.
       *[other] { $changed } frames' files changed since they were added.
    }
    [one] One frame's file is missing{ $changed ->
        [0] .
       *[other] , and { $changed } changed.
    }
   *[other] { $missing } frames' files are missing{ $changed ->
        [0] .
       *[other] , and { $changed } changed.
    }
}

flag-limit = limit
flag-limit-help = Alignment reached a limit (shift, scale or rotation) and would have gone beyond it.
flag-low-score = low score
flag-low-score-help = The frame matched its neighbor less well than the minimum score.
flag-repeating-pattern = repeating pattern
flag-repeating-pattern-help = A repeating pattern matches in several places: the alignment may be off by one period.
flag-no-match = no match
flag-no-match-help = The frame shares no detail with its neighbor.
flag-not-refined = not refined
flag-not-refined-help = Refining against the master frame didn't match well enough; the chained estimate stays.
flag-out-of-focus = out of focus
flag-out-of-focus-help = The frame has no in-focus detail. It is only flagged: leave it out if it adds nothing.
flag-moved = moved
flag-moved-help = Part of the subject moved against the neighboring frame.
flag-off-trend = off trend
flag-off-trend-help = The frame's shift, scale or rotation is far from what its neighbors' predict, on a stack that otherwise changes smoothly from frame to frame: it is out of the order of focus (Sort by scale puts it in place), the camera was knocked, or the alignment slipped. Play the filmstrip there, and leave the frame out if it doesn't line up.
frame-master-help = The frame the others are aligned to, chosen by the processing order. Right-click a frame to make it the master instead.
frame-master-chosen-help = The frame the others are aligned to, chosen by you. Right-click it to let the stack choose again.
frame-make-master = Make master
tip-make-master = Aligns the other frames to this one: they are matched to its brightness and color. A stack already aligned is rebased onto it without reading the frames.
frame-master-automatic = Let the stack choose the master
tip-master-automatic = The processing order chooses the master again: by default, the frame at the stack's narrow end.

## Stack tab

stack-no-project = Open a project or add frames to start.
step-frames = 1. Frames: { $count }
step-align = 2. Align
step-stack = 3. Stack
stack-align = Align
tip-align = Aligns the frames to one another, correcting the terms ticked under Alignment.
stack-check-frames = Check frames
tip-check-frames = Reads the frames to check that they all have the same size, and uses them as shot. Preview and Stack do it first on their own.
align-enabled = Align frames
tip-align-enabled = Turn it off for frames already aligned by other software, or shot with nothing moving and a lens that doesn't breathe: they are then stacked as shot, which skips the alignment's time and its flags.
stack-preview = Preview
stack-run = Stack frames
stack-show-preview = Show the preview
tip-preview = Stacks a quarter-size version in a few seconds, to see what the full stack will look like. Changing a setting does it on its own.
tip-stack = Stacks the aligned frames at full size into a new output, in the background: you can keep changing settings and previewing meanwhile.
align-none = Not aligned yet.
align-off = Alignment is off: the frames will be stacked as shot.
align-as-shot = { $count ->
    [one] One frame checked, stacked as shot.
   *[other] { $count } frames checked, stacked as shot.
}
align-summary = { $aligned } of { $count } frames aligned, { $flagged } flagged, { $rejected } rejected.
align-changed = The alignment settings changed since the frames were aligned: align them again.
align-develop-changed = The develop settings changed since the frames were aligned: align them again.
align-defects-changed = The dust and hot pixel mask changed since the frames were aligned: align them again.
align-moved = The frames' order changed since they were aligned: align them again.
align-order-changed = The processing order changed: Align orders the stack again, without reading the frames.
align-out-of-order = { $count ->
    [one] One frame isn't in the order of its magnification: the stack isn't in the order of focus.
   *[other] { $count } frames aren't in the order of their magnification: the stack isn't in the order of focus.
}
align-sort = Sort by scale
tip-align-sort = Puts the frames in the order of their magnification, which is their order of focus, and aligns them again. Until then, each frame is aligned to a neighbor that isn't its nearest in focus, and narrow framing may keep the field of view of a frame that isn't the narrowest.
align-missing = { $count ->
    [one] One frame isn't aligned yet: align again.
   *[other] { $count } frames aren't aligned yet: align again.
}
learn-more = Learn more
help-title = Help
help-missing = This version of the guide has no such section.
help-online = Open the whole guide online

stack-method = Method
method-pyramid = Pyramid
method-depth-map = Depth map
method-average = Weighted average
method-wavelet = Wavelet
method-both = Both (pyramid and depth map)
tip-method-pyramid = Picks the sharpest detail scale by scale. The best all-rounder, and the best where near and far detail overlap, such as hair, bristles and antennae. Can raise contrast and noise a little.
tip-method-depth-map = Takes each pixel from the frame where it is sharpest. Keeps colors and smooth backgrounds exactly as shot, and needs a contrast threshold. Best for subjects without overlapping detail; it can leave halos at edges.
tip-method-average = Blends every frame, each weighted by its sharpness. Fast and smooth, but softer than the others. Use it for quick results or simple subjects.
tip-method-wavelet = Picks the sharpest detail scale by scale, like the pyramid, and keeps a little more of the finest detail, with about as much noise. Stacks on the CPU only, several times slower than the pyramid.
tip-method-both = Makes a pyramid and a depth-map output from the same frames, to compare them or to retouch one from the other.

setting-radius = Radius
setting-smoothing = Smoothing
tip-radius = How large an area, in pixels, sharpness is measured over. Raise it when noise is mistaken for detail; lower it to keep fine detail such as thin hairs.
tip-smoothing = How gradually the result moves from one frame to the next, in pixels. Raise it to hide seams and halos; lower it when fine detail looks smeared.
tip-radius-pyramid = The pyramid method has no radius or smoothing: it picks detail scale by scale. Its main setting, Grit, is under Advanced.
tip-radius-wavelet = The wavelet method has no radius or smoothing: it picks detail scale by scale. Its settings are under Advanced.

align-terms = Alignment
align-shift = Shift
align-scale = Scale
align-rotation = Rotation
align-brightness = Brightness
tip-align-shift = Corrects frames that moved sideways or up and down. Leave it on unless the camera was locked off and the subject can't move.
tip-align-scale = Corrects the change of magnification as focus moves (focus breathing) or as a rail moves the camera. Leave it on for most stacks.
tip-align-rotation = Corrects frames that turned slightly. Turn it off for stacks on a rail, which can't rotate, to make alignment faster and steadier.
tip-align-brightness = Matches each frame's brightness to the master's, for flickering lights or exposure that drifted.
align-white-balance = White balance
tip-align-white-balance = Matches each frame's color to the master's, for JPEGs shot with automatic white balance or light that changes color. Changes the color, not the brightness.

setting-framing = Framing
framing-narrow = Narrow
framing-wide = Wide
framing-common = Common
tip-framing-narrow = Crops to the field of view of the stack's narrow end: every frame covers every pixel. The safe default.
tip-framing-wide = Keeps the widest field of view: the edges come from fewer frames, and parts no frame covers are transparent.
tip-framing-common = Crops to what every frame covers once aligned.

advanced = Advanced
setting-grit = Grit
tip-grit = How much the finest detail is blended from the sharpest frames rather than taken from the single sharpest one. Raise it to reduce speckled noise in smooth areas; lower it for crisper fine texture.
setting-range-limit = Range limit
tip-range-limit = Keeps each pixel within the brightness the frames have there, which stops the halos and overshoot the pyramid method can make. Lower it only to let contrast rise.
setting-levels = Levels
tip-levels = How many detail scales the pyramid has (0 chooses from the image's size). Rarely needs changing.
setting-tone = Tone
tone-compress = Compress
tone-clip = Clip
tone-keep = Keep (unclipped)
tip-tone = What happens to the few values the pyramid pushes beyond white or black: compressed back smoothly, clipped, or kept for editing later in a 32-bit file.
setting-decisions = Decisions
decisions-luminance = By luminance
decisions-channels = By channel
tip-decisions = Whether the sharpest detail is picked once for all colors, or for each color channel on its own. By channel can help with color fringes, but may shift colors.
setting-noise-floor = Noise floor
tip-noise-floor = How noisy the frames are, in percent of white (0 turns it off). Fine detail weaker than this is treated as noise and blended from several frames instead of taken from the noisiest. Raise it for high-ISO frames; too high, it softens fine detail.
setting-window = Window
window-small = 3 px
window-large = 5 px
tip-window = How many pixels across the wavelet method measures detail over. 3 follows fine detail most closely; 5 ignores more noise.
setting-lowpass = Coarse tones
lowpass-focus = From sharp frames
lowpass-average = Average
lowpass-select = Most chosen frame
tip-lowpass = Where the wavelet method takes the broad tones from: the frames in focus at each place (the default), the average of all frames (which can lighten dark objects), or the single frame chosen most often (which can show blotches on smooth backgrounds).
setting-wavelet = Filter
wavelet-bior22 = Bior 2.2
wavelet-db2 = Daubechies 2
tip-wavelet = The wavelet filter. Bior 2.2, the default, is symmetric and keeps edges in place; Daubechies 2 is an alternative to compare.
setting-consistency = Consistency filter
tip-consistency = Replaces isolated picks of a frame, which noise makes, with the frame chosen around them. Leave it on.
setting-power = Power
tip-power = How strongly the sharpest frame wins in the blend. Raise it for a crisper result, lower it for a smoother one.
threshold-when-stacking = Its contrast threshold is set when you stack.

align-heading = Alignment
align-refine = Refine against the master
tip-align-refine = Aligns each frame again directly against the master frame, so that small errors don't add up along a long stack, and keeps a frame that matches the master where its neighbor would have rejected it. Helps shallow stacks of similar frames most.
align-max-shift = Largest shift (%)
align-max-scale = Largest scale change (%)
align-max-rotation = Largest rotation (°)
tip-align-limits = How far alignment may move, scale or turn a frame relative to the master. Raise a limit when frames are flagged for reaching it.
align-min-score = Lowest match score
tip-align-min-score = How well a frame must match its neighbor to count as aligned, from 0 to 1. Lower it for difficult, low-detail stacks.
align-reject = Reject failed frames
tip-align-reject = Leaves out the frames whose alignment failed or reached a limit. Off, they are only flagged.
align-resolution = Alignment resolution
tip-align-resolution = The size, in pixels, frames are reduced to for alignment. Alignment is already sub-pixel; higher values cost time for little gain.
align-automatic-order = Start from the narrow end
tip-align-automatic-order = Aligns from the end of the stack with the narrower field of view, so that every frame covers the output.
align-reverse-order = Reverse the order
tip-align-reverse-order = Processes the stack from its other end.
align-min-sharp = Out-of-focus limit
tip-align-min-sharp = Flags frames with less in-focus detail than this, such as the blurred ones at the start and end of a stack, so that you can leave them out.
align-min-motion = Smallest movement flagged (px)
tip-align-min-motion = Flags frames in which part of the subject moved at least this many pixels against the frame before, where the frame is in focus.
align-detect-defects = Detect dust and hot pixels
tip-align-detect-defects = Finds the dust and hot pixels that stay at the same place in every frame, and paints them out before aligning.
stack-reset = Reset stacking settings
align-reset = Reset alignment settings

threshold-title = Contrast threshold
threshold-text = Areas in black are below the threshold: too smooth or blurred to tell which frame is sharpest, so their depth is filled from around them. Raise it until noise and smooth background turn black, while the subject's detail stays visible.
threshold-auto = Automatic
threshold-percentile = Percentile
threshold-level = Level
tip-threshold-mode = Automatic picks a threshold from the image; Percentile fills at least that share of the image; Level sets the contrast directly.
tip-threshold = Drag to raise or lower the threshold; the picture follows.
threshold-measuring = Measuring focus…
threshold-below = { $share }% of the image is below the threshold.
threshold-continue = Continue

outputs-heading = Outputs
output-compare = Compare
tip-compare = Pick two outputs to compare them side by side or with a split line.
compare-split = Split
compare-side = Side by side
compare-hint = Pick two outputs to compare them.
made-auto = automatic threshold
made-percentile = fills { $value }%
made-level = threshold { $value }

## Filmstrip

film-play = Play
film-stop = Stop
film-as-shot = As shot
film-aligned = Aligned
film-crop = 100% crop
film-crop-make = Crop at 100%
tip-film-crop = Reads every frame at full size and crops the region the viewer shows, aligned, so that the filmstrip plays movement of a few pixels that the small previews hide. Takes about as long as reading the frames once.
tip-film-crop-play = Plays the crops at 100% rather than the small previews.
tip-film = Drag up and down over the thumbnails to play the stack frame by frame, and spot what moved between frames. Escape returns to the viewer.
film-thumbnail = Preview of { $name }
tip-film-as-shot = Plays the frames as they were shot rather than aligned: alignment's own corrections then show as movement.
film-caption = Frame { $index } of { $count }: { $name } ({ $how })
quality-master = master
quality-rejected = rejected
quality-score = match { $score }
quality-tip = Match score { $score } · shift { $x }, { $y } px · scale { $scale }% · rotation { $rotation }° · brightness ×{ $gain }
quality-tip-white-balance = White balance: red ×{ $red } · green ×{ $green } · blue ×{ $blue }

## Retouch tab

retouch-nothing = Stack the frames first: retouching paints onto an output.
retouch-output = Output
retouch-pick-output = Pick an output
retouch-opening = Opening the output for retouching…
retouch-repainting = Loading the sources to paint the strokes again…
retouch-hint = Pick an output to retouch in the panel on the right.
retouch-layers = Layers
retouch-no-layers = No layers yet: the first stroke makes one.
retouch-layer = { $name } ({ $strokes ->
    [one] one stroke
   *[other] { $strokes } strokes
})
retouch-left-out = { $strokes ->
    [one] One stroke of { $layer } paints
   *[other] { $strokes } strokes of { $layer } paint
} from { $why ->
    [frame-removed] frame { $source }, which was removed from the project
    [frame-not-aligned] frame { $source }, which the alignment no longer has
   *[output-removed] output { $source }, which was removed
}: { $strokes ->
    [one] it is
   *[other] they are
} left out when the strokes are painted again.
tip-left-out = The result shown may still hold these strokes, painted while their source was there. Undo, hiding a layer and exporting paint the strokes again, without them; adding the frame back and aligning again brings them back.
tip-layer-visible = Show or hide this layer's strokes.
tip-layer-active = Strokes go into this layer.
retouch-add-layer = Add layer
retouch-remove-layer = Remove layer
retouch-source = Source
retouch-standin = Source: preview while the frame loads
retouch-source-frame = Frame: { $name }
retouch-source-output = Output: { $name }
retouch-source-none = No source yet: pick a frame or an output, or Ctrl+click the output.
retouch-source-loading = Loading the source…
retouch-frame = Frame
retouch-other-output = Other output
retouch-pick = Pick…
retouch-follow = Follow the sharpest frame
tip-follow = While the pointer rests on a point of the output, the source becomes the frame where that point is sharpest.
retouch-jump-hint = Ctrl+click a point of the output to use the frame where it is sharpest.
retouch-map = Map sharpest frames
tip-map = Measures the frames' focus once, so that clicking a point can jump to the frame where it is sharpest.
retouch-mapping = Mapping the sharpest frames…
retouch-brush = Brush
brush-details = Details
brush-pixels = Pixels
brush-darken = Darken
brush-lighten = Lighten
brush-eraser = Eraser
tip-brush-details = Paints the source's detail, its brightness and color matched to the output so that strokes blend in, with a hard edge where there is fine detail. The brush for most retouching.
tip-brush-pixels = Paints the source exactly as it is, with the hardness you set.
tip-brush-darken = Paints the source only where it is darker than the result: dark bristles or hairs over a light background.
tip-brush-lighten = Paints the source only where it is lighter than the result: light hairs over a dark background.
tip-brush-eraser = Brings back the output as it was stacked.
brush-size = Size
tip-brush-size = The brush's diameter, in pixels of the output. [ and ] make it smaller and larger.
brush-hardness = Hardness
tip-brush-hardness = How much of the brush paints fully before its edge fades: low for a soft edge that blends, high for a crisp one.
brush-opacity = Opacity
tip-brush-opacity = How strongly a stroke paints.
brush-pressure = Use pen pressure
tip-brush-pressure = A pen's pressure makes the brush smaller, where the system reports it (Windows).
retouch-boost = Brightness boost
tip-boost = Shows both images brighter, to work in dark regions. It changes only what you see, not the output.

## Export tab

export-nothing = Stack the frames first: each stack is an output to export.
export-settings = Export settings
export-format = Format
tip-export-format = TIFF for editing; PNG for the web without loss; JPEG for sharing; DNG to develop the stack as a RAW file; OpenEXR for compositing, in 32-bit float.
export-depth = Bit depth
tip-export-depth = 16 bits keep smooth gradients through later editing; 8 bits are enough for a final picture; 32-bit float keeps every value, and the extended range; 16-bit float keeps the extended range in a file about half the size, to about three digits.
export-depth-8 = 8-bit
export-depth-16 = 16-bit
export-depth-32 = 32-bit float
export-depth-16-float = 16-bit float
export-compression = Compression
tip-tiff-compression = Deflate and LZW lose nothing and make smaller files; uncompressed files open in every program.
tip-exr-compression = ZIP suits most pictures; PIZ suits noisy ones; all of them lose nothing.
tip-dng-compression = Lossless JPEG (16-bit files) and Deflate (32-bit float files) make smaller files that lose nothing.
compression-none = None
compression-deflate = Deflate
compression-lzw = LZW
compression-zip = ZIP
compression-zips = ZIP, line by line
compression-piz = PIZ
compression-rle = RLE
compression-lossless-jpeg = Lossless JPEG
export-exr-half = Half floats
tip-exr-half = 16-bit floats: half the size, with less precision.
export-jpeg-quality = Quality
tip-jpeg-quality = 90 to 95 for a picture to keep, 75 to 85 for the web.
export-subsampling = Color detail
tip-jpeg-subsampling = Full color detail (4:4:4) keeps fine colored edges; 4:2:0 makes smaller files.
subsampling-444 = Full (4:4:4)
subsampling-422 = Half across (4:2:2)
subsampling-420 = Quarter (4:2:0)
export-dng-look = Look
tip-dng-look = Rendered keeps the colors as the stack has them; raw leaves them to the RAW developer.
dng-look-rendered = Rendered
dng-look-raw = Raw
export-dng-preview = Embed a preview
tip-dng-preview = A small picture at the front of the file, which file browsers show without developing it.
export-extended-range = Retain extended range
tip-extended-range = Keeps the stack's values beyond black and white, before they were brought into range, for editing in floats. Only float files can hold them.
export-profile = Color profile
export-profile-input = Keep the frames' profile
tip-profile-input = The profile the frames were shot or exported in, embedded in the file.
export-profile-srgb = sRGB
tip-profile-srgb = The web's and most screens' colors: the safest choice for sharing.
export-profile-pro-photo = Wide gamut (ProPhoto RGB)
export-profile-rec2020 = Wide gamut (Rec. 2020)
tip-profile-wide = Keeps saturated colors that sRGB can't hold, for editing; convert to sRGB before sharing.
export-metadata = Copy metadata from frame
tip-export-metadata = The camera, lens, exposure, date, place and keywords of the frame, in the file.
tip-metadata-frame = The frame, counted from 1 in the frame list's order, whose metadata the file gets.
export-template = File name
tip-export-template = The file's name without its extension. The tokens below are filled in.
export-tokens = Tokens: { $tokens }
export-alongside = Also export
export-depth-map = Depth map
tip-export-depth-map = Which frame each point is sharpest in, as a 16-bit gray TIFF beside the output: for masks and 3D.
export-confidence-map = Confidence map
tip-export-confidence-map = How sure the depth map is at each point, as a 16-bit gray TIFF beside the output.
export-maps-none = Only depth-map outputs have a depth map and a confidence map.
export-aligned-frames = Aligned frames
tip-export-aligned-frames = Every frame as it was aligned onto the output's canvas, as 16-bit TIFF files in a folder of their own: for retouching in other programs.
export-aligned-as-output = In the output's format
tip-export-aligned-as-output = Writes the aligned frames in the format, bit depth, compression and color profile set above for the output, rather than as 16-bit TIFF: as JPEG for a quick look, say.
export-pick = Pick an output to export.
export-estimate = { $size } in { $files ->
    [one] one file
   *[other] { $files } files
}
export-estimate-about = About { $size } in { $files ->
    [one] one file
   *[other] { $files } files
}
tip-export-estimate = Compressed files' sizes depend on the picture: the main file's is measured on a few crops of the output, which takes a moment, so it is close but not exact; the files alongside are a guess.
export-overwrite = Replace files that exist
tip-export-overwrite = Off, an export that would replace a file stops and says which.
export-run = Export…
tip-export-run = Writes the output, and what goes with it, into a folder you pick.
export-remove = Remove output

## Presets

menu-presets = Presets
presets-built-in = Built-in presets
presets-apply-file = Apply a preset file…
presets-save = Save as preset…
presets-save-title = Save as preset
preset-apply-title = Apply { $name }
preset-apply-groups = The settings to take from it:
preset-apply = Apply
preset-name = Name
preset-description = Description
preset-save-groups = The settings to save:
preset-complete = Every setting, the defaults too
tip-preset-complete = On, applying the preset gives these settings whatever the project had. Off, it holds only what you changed, and layers over other settings.
preset-save = Save…
preset-group-develop = RAW develop
preset-group-align = Alignment
preset-group-stack = Stacking
preset-group-output = Output
notice-preset-applied = Applied { $name }.
notice-preset-saved = Saved the preset as { $path }
notice-preset-empty = { $name } holds no settings.

## Batch tab

batch-intro = Stacks every stack in a folder (a folder of stack folders, or one folder of frames to split) into projects and files, as the preset's output settings say, with a summary.
batch-input = Stacks folder
batch-output = Results folder
batch-preset = Preset
batch-preset-file = A preset file
batch-preset-path = Preset file
batch-method = Method: { $method } (as in the Stack tab)
batch-run = Run batch

## Preferences

prefs-title = Preferences
prefs-memory = Memory
prefs-memory-suggested = Use the suggested
prefs-memory-installed = This computer has { $installed } GB; { $suggested } MiB is suggested.
prefs-memory-unknown = The memory installed isn't known; { $suggested } MiB is suggested.
prefs-memory-help = Stacking keeps its work in memory up to this much. Beyond it, the work goes to the cache folder on disk: slower, but large stacks never run out of memory. A quarter of the memory installed leaves the rest for the system and your other programs.
prefs-compute = Processing
prefs-device-auto = The GPU when it passes its test, otherwise the CPU
tip-device-auto = The graphics card stacks when it computes what the CPU does, checked when FloraStack starts.
prefs-device-cpu = The CPU only
tip-device-cpu = Never the graphics card: when its driver misbehaves.
prefs-device-gpu = Any GPU, software ones too
tip-device-gpu = Software renderers compute correctly, but more slowly than the CPU: for testing.
prefs-test-gpu = Test the GPU
tip-test-gpu = Runs the GPU's self-test again, now: after a driver update, say.
prefs-gpu-passed = The GPU passed: { $name }
prefs-gpu-unused = The CPU stacks: { $reason }
prefs-cache = Cache
prefs-cache-help = Temporary projects and the work beyond the memory above go here. Temporary projects made before stay where they are.
prefs-cache-projects = Temporary projects
prefs-cache-tiles = Stacking's work on disk
prefs-cache-project = The open project's cache
prefs-cache-sources = Frames warped for retouching (in the project's cache)
prefs-source-limit = Keep frames warped for retouching up to
tip-source-limit = A frame used as a retouch source is kept warped onto the output, at full precision (about 300 MB for 24 MP), so that picking it again is quick. Beyond this, the least recently used are removed; they are warped again when needed, and nothing painted changes.
prefs-cache-clean = Clean up
prefs-orphan-days = Offer unnamed projects for the trash after
prefs-days = {" "}days
tip-orphan-days = Projects you never named stay in the cache folder. Once one has gone unused this long, you are asked at startup whether to move it to the trash. Nothing goes without your say.
prefs-temporary-limit = Keep unnamed projects up to
prefs-no-limit = no limit
tip-temporary-limit = When the projects you never named take more than this, the least recently used are offered for the trash at startup too, whatever their age: the open one and the most recently used one always stay. Nothing goes without your say. 0 for no limit.
drive-removable = The cache folder is on a removable drive: what is moved to the trash from there may be deleted for good.
drive-network = The cache folder is on a network drive: what is moved to the trash from there may be deleted for good.
tip-cache-clean = Removes what stacks that crashed left on disk.
prefs-autosave = Autosave
prefs-minutes = {" "}min
prefs-autosave-help = after the first unsaved change; 0 for never.
prefs-appearance = Appearance
prefs-theme = Theme
prefs-theme-dark = Dark
prefs-theme-light = Light
prefs-language = Language
# The choice that follows the system's language; { $name } is that language's name.
language-system = System default ({ $name })
# A language whose translation no one who speaks it has reviewed yet.
language-beta = { $name } (beta)
prefs-display = Display profile
prefs-display-automatic = Automatic
tip-display-automatic = The profile your system has for the display the window is on, looked up again when the window moves to another display.
prefs-display-srgb = sRGB
tip-display-srgb = Show images as sRGB, whatever the display.
prefs-display-file = Profile file
tip-display-file = An ICC profile file, used on every display, such as one your calibration software made.
prefs-display-help = How the viewer's colors are made for your monitor. Where the system manages colors itself (Windows' automatic color management or HDR), the viewer sends sRGB and lets the system convert it.
display-profile-using = Showing images through { $name }.
display-srgb-chosen = Showing images as sRGB.
display-srgb-system = Showing images as sRGB: the system converts them for this display.
display-srgb-none = Showing images as sRGB: this display has no profile.
display-srgb-unusable = Showing images as sRGB: the display profile can't be used ({ $reason }).
prefs-privacy = Privacy
prefs-no-telemetry = { $name } sends nothing anywhere: no telemetry, no usage statistics, no crash reports, no update checks. Your photos and settings stay on this computer.
prefs-ok = OK

## The viewer

view-hint = Drop frames, a folder or a project here.
view-hint-web = Drop frames here.
view-loading = Loading…
drop-hint = Drop to open or add

## Banners

orphans-found = { $count ->
    [one] One temporary project you haven't used lately takes
   *[other] { $count } temporary projects you haven't used lately take
} { $size } MB.
orphans-trash = Move to the trash
orphans-keep = Keep

## Dialogs

cancel = Cancel
close = Close
browse = Browse…
unsaved-title = Unsaved changes
unsaved-text = The project has changes that aren't saved.
unsaved-save = Save
unsaved-discard = Don't save
save-as-name = Name
save-as-folder = In folder
save-as-save = Save
about-version = Version { $version }
about-text = Free, open-source focus stacking. Licensed under the MIT or Apache 2.0 license.
stacks-title = Stacks found
stacks-found = { $count } stacks in that folder. Pick one to add:
stacks-found-web = { $count } stacks among those files. Pick one to add:
stacks-stack = { $first } and the following, { $count } frames

## Command palette

palette-hint = Type a command or an action…
palette-parameters = Parameters:
palette-json = Edit as JSON
palette-json-tip = Write the parameters as JSON instead of the form, or go back to the form.
palette-form-invalid = A JSON field doesn't parse: correct it first.
palette-run = Run
palette-back = Back
palette-nothing = Nothing matches.

## Scientific export and annotation controls
export-scientific = Scientific outputs and annotations
export-calibrated-depth = Calibrated depth (float TIFF, µm)
export-known-step = Capture step is known
export-z-step = Signed step
export-z-origin = First capture Z
export-z-convention = Z follows the recorded capture order, including disabled or rejected frames. Negative steps reverse travel.
export-contribution-maps = Per-frame contribution maps
export-alignment-csv = Alignment parameters CSV
export-sidecar-always = Every export includes a JSON sidecar with settings, version and input hashes.
export-calibration = Objective or magnification calibration
calibration-none = No calibration
calibration-master = Measure pixels per micrometer in the alignment master's image. Canvas scaling is applied automatically.
calibration-name = Profile name
calibration-profile = Calibration profile
calibration-ppm = Pixels per micrometer
calibration-save = Save and use calibration
calibration-delete = Delete profile
export-annotations = Render annotation layers
annotation-remove = Remove layer
annotation-white = White ink
annotation-text-size = Text height (px)
annotation-auto-length = Automatic scale length
annotation-position = Position
annotation-top-left = Top left
annotation-top-right = Top right
annotation-bottom-left = Bottom left
annotation-bottom-right = Bottom right
annotation-style = Bar style
annotation-solid = Solid
annotation-bracket = Bracket
annotation-x = Horizontal position
annotation-y = Vertical position
annotation-add-scale = Add scale bar
annotation-scale-name = Scale bar
annotation-label = Label text
annotation-add-label = Add text label
parallax-title = 3D model and stereo
parallax-relative = Relative focus depth; reverse if the first frame is farthest away. Hidden surfaces remain holes.
parallax-confidence = Minimum confidence
parallax-smoothing = Depth smoothing
parallax-reverse = Reverse depth direction
parallax-relief = Relief height
parallax-baseline = Stereo baseline
parallax-jump = Maximum depth jump
parallax-resolution = Image size limit
parallax-grid = Mesh grid limit
parallax-frames = Animation frames
parallax-fps = Animation fps
parallax-view = Build 3D preview
parallax-show = Show 3D relief
parallax-orbit = Drag to orbit, scroll to zoom, double-click to reset.
parallax-glb = Export GLB…
parallax-obj = Export OBJ…
parallax-parallel = Export parallel pair…
parallax-cross = Export cross-eyed pair…
parallax-anaglyph = Export red-cyan anaglyph…
parallax-animation = Export rocking GIF…
parallax-exported = Parallax export completed.
relief-gpu-needed = The 3D orbit viewer needs a wgpu renderer.

# The Adjust tab.
adjust-nothing = Stack the frames first: adjustments apply to an output.
adjust-output = Output
adjust-pick-output = Pick an output
adjust-opening = Opening the output for adjusting…
adjust-hint = Pick an output to adjust in the panel on the right.
adjust-before = Before
tip-adjust-before = Shows the output as it was stacked, without its adjustments or its crop, to compare.
adjust-show-mask = Show mask
tip-adjust-show-mask = Tints the selected mask's region red.
adjust-reset = Reset all
tip-adjust-reset = Removes every adjustment and mask of this output, as one step that Undo takes back.
adjust-geometry = Crop & rotate
adjust-rotate-left = Rotate left
tip-adjust-rotate-left = Turns the image a quarter turn counter-clockwise.
adjust-rotate-right = Rotate right
tip-adjust-rotate-right = Turns the image a quarter turn clockwise.
adjust-mirror-horizontal = Mirror horizontally
tip-adjust-mirror-horizontal = Swaps left and right.
adjust-mirror-vertical = Mirror vertically
tip-adjust-mirror-vertical = Swaps top and bottom.
adjust-straighten = Straighten
tip-adjust-straighten = Turns the image by a small angle, clockwise when higher, and keeps the largest part without empty corners.
adjust-crop = Crop
tip-adjust-crop = Shows the whole image with a frame around the part to keep.
adjust-ratio = Ratio
adjust-ratio-free = Free
adjust-ratio-original = Original
adjust-crop-done = Done
tip-adjust-crop-done = Shows the cropped image. Enter and Escape do too.
adjust-crop-reset = Reset crop
tip-adjust-crop-reset = Keeps the whole image again, not straightened.
adjust-crop-hint = Drag the frame's corners and sides to size it, or inside it to move it.
adjust-light = Light
adjust-color = Color
adjust-detail = Detail
adjust-exposure = Exposure
tip-adjust-exposure = Brightness in stops: +1 is twice as bright.
adjust-contrast = Contrast
tip-adjust-contrast = Spreads the tones apart around middle gray, or draws them together.
adjust-highlights = Highlights
tip-adjust-highlights = Brightness of the bright tones; lower brings back detail in them.
adjust-shadows = Shadows
tip-adjust-shadows = Brightness of the dark tones; higher opens them up.
adjust-whites = Whites
tip-adjust-whites = Moves the white point.
adjust-blacks = Blacks
tip-adjust-blacks = Moves the black point.
adjust-temperature = Temperature
tip-adjust-temperature = Warmer (higher) or cooler (lower) than the output as stacked.
adjust-tint = Tint
tip-adjust-tint = Magenta (higher) or green (lower).
adjust-vibrance = Vibrance
tip-adjust-vibrance = Saturation that spares colors already saturated. The whole image only.
adjust-saturation = Saturation
tip-adjust-saturation = Saturation of every color alike; the lowest is black and white.
adjust-texture = Texture
tip-adjust-texture = Contrast of fine detail and surface texture.
adjust-clarity = Clarity
tip-adjust-clarity = Contrast of mid-sized detail: punch when higher, softness when lower.
adjust-dehaze = Dehaze
tip-adjust-dehaze = Removes haze, or adds it.
adjust-sharpening = Sharpening
tip-adjust-sharpening = How much the image is sharpened.
adjust-sharpen-radius = Radius
tip-adjust-sharpen-radius = The size of the detail sharpening works on, in pixels.
adjust-sharpen-detail = Detail
tip-adjust-sharpen-detail = How much sharpening favors fine detail over edges.
adjust-sharpen-masking = Masking
tip-adjust-sharpen-masking = Limits sharpening to edges, sparing smooth areas.
adjust-noise-reduction = Noise reduction
tip-adjust-noise-reduction = Smooths luminance noise.
adjust-noise-detail = Detail
tip-adjust-noise-detail = How much detail noise reduction keeps.
adjust-color-noise = Color noise
tip-adjust-color-noise = Smooths colored speckles.
adjust-masks = Masks
adjust-no-masks = No masks: the sliders above adjust the whole image.
tip-adjust-mask-visible = Shows or hides the mask's adjustments.
adjust-mask-unnamed = Mask { $id }
adjust-add-mask = Add mask
adjust-remove-mask = Remove mask
adjust-shape-subject = Sharp areas
adjust-shape-background = Soft areas
adjust-shape-object = Subject (AI)
adjust-shape-described = Described (AI)
adjust-object-hint = Click the subject on the image to select it with the AI model.
adjust-shape-ai-background = Background (AI)
adjust-ai = AI selection
adjust-model-missing = AI selection needs Meta's SAM 3 model (3.4 GB), which FloraStack doesn't include.
adjust-model-download = Download page
adjust-model-license = SAM License
adjust-model-steps = On the download page, accept Meta's license, then download model.safetensors, vocab.json and merges.txt into one folder, and choose it here.
adjust-model-choose = Choose the model's folder…
tip-adjust-model-choose = FloraStack checks the files (which takes a moment over 3.4 GB) and remembers the folder.
adjust-model-checking = Checking the model's files…
adjust-ai-working = The AI model is working… The first selection loads the model and reads the image, which can take a minute.
adjust-describe-hint = What to select, such as insect
adjust-describe-select = Select
adjust-object-selected = Selected by the AI model. Click again to add to it; Alt-click to leave a part out.
adjust-described = Everything the AI model sees as “{ $text }”.
adjust-shape-depth = Depth range
adjust-shape-linear = Linear gradient
adjust-shape-radial = Radial gradient
adjust-shape-brush = Brush
adjust-shape-luminance = Luminance range
adjust-shape-color = Color range
adjust-shape-whole = Whole image
adjust-mask-name = Name
adjust-invert = Invert
tip-adjust-invert = Selects what the mask leaves out instead.
adjust-refine = Refine edges
tip-adjust-refine = Makes the mask's edges follow the image's.
adjust-amount = Amount
tip-adjust-amount = How strongly the mask applies its adjustments.
adjust-components = Shapes
adjust-op-add = Add
adjust-op-subtract = Subtract
adjust-op-intersect = Intersect
adjust-remove-component = Remove
tip-adjust-remove-component = Removes this shape from the mask.
adjust-add-component = Add shape
adjust-mask-adjustments = Mask adjustments
adjust-sharpness = Sharpness
tip-adjust-sharpness = Sharpens (higher) or softens (lower) where the mask selects.
adjust-noise = Noise
tip-adjust-noise = Reduces noise (higher) where the mask selects.
adjust-feather = Feather
tip-adjust-feather = How softly the ellipse fades out at its edge.
adjust-angle = Angle
tip-adjust-angle = The ellipse's rotation, in degrees.
adjust-luminance-low = Darkest
tip-adjust-luminance-low = The darkest tone selected fully, in stops: 0 is eight stops below white, 1 white.
adjust-luminance-high = Brightest
tip-adjust-luminance-high = The brightest tone selected fully; at 1, everything brighter too.
adjust-low-feather = Fade below
tip-adjust-low-feather = How far below the darkest tone the selection fades out.
adjust-high-feather = Fade above
tip-adjust-high-feather = How far above the brightest tone the selection fades out.
adjust-depth-from = From
tip-adjust-depth-from = Where the range starts: 0 is the stack's first frame, 1 its last.
adjust-depth-to = To
tip-adjust-depth-to = Where the range ends.
tip-adjust-depth-feather = How far beyond the range the selection fades out.
adjust-refine-color = Tolerance
tip-adjust-refine-color = Higher selects only colors very close to the samples.
adjust-color-samples = { $count ->
    [one] One color sampled
   *[other] { $count } colors sampled
}
adjust-clear-samples = Clear samples
adjust-brush-strokes = { $count ->
    [one] One stroke
   *[other] { $count } strokes
}
adjust-linear-hint = Drag the two handles on the image: full effect at the first, none at the second.
adjust-brush = Brush
adjust-brush-size = Size
tip-adjust-brush-size = The brush's radius, as a share of the image's long side.
tip-adjust-brush-feather = How softly the brush's edge fades.
adjust-brush-flow = Flow
tip-adjust-brush-flow = How much each dab adds.
adjust-erase = Erase
tip-adjust-erase = Takes away what earlier strokes painted.
adjust-brush-hint = Drag on the image to paint the mask.
adjust-pick-color = Pick a color
adjust-picking = Click the image…
tip-adjust-pick-color = Click the image to add the color there to the color range.
adjust-map-depth = Map the depth
tip-adjust-map-depth = Measures which frame was in focus at each point, once, for the depth range.
adjust-mapping-depth = Measuring the stack's depth…
