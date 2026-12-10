# The LightCraft dependency

FloraStack reads and writes image files, decodes and develops camera RAW files, and renders the adjustments users make to an output, with the help of [LightCraft](https://github.com/storytold/lightcraft)'s crates (MIT OR Apache-2.0), rather than writing its own TIFF, EXIF, XMP and RAW code. This page says what is pinned, how the dependency is kept in bounds, and how to move the pin.

## What is pinned

LightCraft doesn't publish its crates to crates.io (the `lightcraft` crate there is an unrelated project), so they come from its git repository, all at one commit: `192ff72923c39e6623f2c7ff67ab3a119deb8071`, "Release 0.20.0" on `main`. The commit is written once per crate in `[workspace.dependencies]` in the root `Cargo.toml`, and `Cargo.lock` records it.

| Crate | Features | Used by | What for |
|---|---|---|---|
| `lightcraft-tiff` | (has none) | codecs | Reading and writing TIFF directories: the EXIF block FloraStack writes, the IFDs of the TIFF and DNG writers (which FloraStack serializes itself, a band of rows at a time, in the layout of LightCraft's writer), and the layout of the 9 to 15-bit TIFF files it unpacks itself |
| `lightcraft-codecs` | `parallel` only | codecs, raw | The JPEG and PNG encoders, format sniffing, ICC profile parsing and writing, and the color-managed decoder used for CMYK files and LUT-based profiles; for `florastack-raw`, the linear Rec. 2020 profile that developed frames are tagged with (the same bytes `florastack-codecs` writes for that space) |
| `lightcraft-meta` | (has none) | codecs | Finding EXIF, IPTC and XMP in a file, parsing them, and merging XMP |
| `lightcraft-color` | (has none) | codecs, raw, edit | Chromaticities, matrices, Bradford adaptation, and color temperature and tint |
| `lightcraft-raw` | `jxl` only | codecs, raw | For `florastack-codecs`, the lossless-JPEG encoder of compressed DNG. For `florastack-raw`, everything about RAW files: the decoders, normalization (black and white levels, DNG opcode lists, active area), the demosaics (bilinear, AHD, X-Trans), highlight reconstruction, the DNG color model and the measured camera matrices |
| `lightcraft-pipeline` | (has none) | raw, edit | For `florastack-raw`, three pieces of the develop pipeline called on their own: noise reduction (`local::apply_nr`), lateral chromatic-aberration estimation (`optics::estimate_lateral_ca`) and automatic white balance (`auto::auto_wb`); developed frames stay linear. For `florastack-edit`, the renderer (`render_cached`), which applies an output's adjustments and masks to it as to a rendered (display-referred) photo, whose neutral rendering is the photo itself: the camera looks and filmic curve it has for RAW sources are never used |
| `lightcraft-develop` | (has none) | raw, edit | The edit model: for `florastack-raw`, the noise-reduction sliders `local::nr_params` reads, so that FloraStack's strengths map to LightCraft's parameters as LightCraft maps its own; for `florastack-edit`, the settings and masks its own adjustments are translated into |
| `lightcraft-raster` | `parallel` (its default) | raw, edit | The RGB image type of the steps above, and the resampler for sensors with non-square photosites and for an output's coverage |
| `lightcraft-geom` | (has none) | edit | The points that masks are given to the pipeline as, and the crop's frame: fitting it in a straightened image and dragging it (the pixels are turned and cropped by FloraStack, after the pipeline) |
| `lightcraft-gpu` | (none of its own) | edit, native only | The develop pipeline on the GPU (wgpu compute), for the Adjust tab's previews (`try_render`), with its device on the best hardware adapter and its shutdown before the process ends; files are rendered on the CPU. It brings `lightcraft-faces`, whose face models FloraStack never runs |

`lightcraft-pipeline` brings `lightcraft-inpaint` along (both pure Rust; `lightcraft-inpaint` ports PhotoCraft's inpainting code, which `NOTICE` credits). None of these is LightCraft's engine, catalog or UI crate, and `cargo tree -p florastack-raw -p florastack-edit -e normal,build --target all` shows no `cc` or `cmake`, and no `-sys` crate with a build of its own: `windows-sys`, `js-sys` and `web-sys` are bindings, and so is `renderdoc-sys`, which wgpu brings here as it does for `florastack-gpu`. Its `segment` crate (an AI subject selection whose model weights aren't permissively licensed) and its AI denoise, which works on a RAW file's mosaic, aren't used: an output's subject, background and depth masks come from the stack's own focus.

`lightcraft-codecs`' default features add JPEG XL (`jxl`) and AVIF encoding (`avif`), which FloraStack doesn't need; `avif` would bring in rav1e and, through it, libfuzzer-sys, whose build compiles C++ with the `cc` crate. `lightcraft-raw`'s `jxl` feature (its default, which the workspace manifest turns off and `florastack-raw` turns back on) reads JPEG XL compressed DNGs (DNG 1.7), which newer versions of Adobe DNG Converter and Lightroom write, through jxl-oxide (pure Rust, MIT OR Apache-2.0, with brotli-decompressor, BSD-3-Clause or MIT). It is on because DNG is how users of other raw converters bring their files, and it costs no C code; Cargo's feature unification turns it on for `florastack-codecs` too, which never reads DNG. Neither crate pulls in a C library with the features above.

What `florastack-raw` leaves out of LightCraft's develop code on purpose, because stacking needs linear, scene-referred data and the same geometry in every frame: the pipeline's renderer with its tone map, filmic shoulder and looks; a DNG's own profile look (`ProfileHueSatMap`, `ProfileLookTable`, `ProfileToneCurve`, `ProfileGainTableMap`) and `BaselineExposure`; and the lens warps a file records (DNG `WarpRectilinear` and the cameras' own corrections), unless `DevelopSettings::lens_distortion` asks for them. The camera looks LightCraft's engine fits to a camera's embedded JPEG, and its bundled camera profiles, live in its engine crate, which FloraStack doesn't use: cameras without a color matrix of their own or in `lightcraft_raw::spectral` develop with a neutral fallback model, and `florastack-raw` says so (`ColorSource::Fallback`).

LightCraft's types never appear in FloraStack's public APIs. `florastack-codecs` wraps their errors in its opaque `BackendError` and exposes its own `ImageDecoder` and `ImageEncoder` traits; `florastack-raw` does the same with its own `BackendError`, its `RawDecoder` trait and the plain data of `RawFrame` (normalized samples, the color filter array, the DNG color model), and `florastack-edit` with its own `Adjustments`, which it translates into LightCraft's settings, and `EditError`. So the pin can move, or another implementation replace a crate, without changing a caller: a new LightCraft commit touches `crates/raw/src/decoder.rs` and the steps in `develop.rs` and `color.rs` at most, and another RAW decoder implements `RawDecoder`.

## Policy exceptions

The dependency needs two exceptions to the dependency policy, each in `deny.toml` with its reason:

- **Two git sources.** `[sources] allow-git` lists `https://github.com/storytold/lightcraft` and `https://github.com/storytold/craft-libs`, the same owner's shared library repository, from which `lightcraft-raw` takes `craft-crw` (its Canon CRW decoder: pure Rust, MIT OR Apache-2.0, depending on `thiserror` alone) at a commit LightCraft's own manifest pins. `required-git-spec = "rev"` makes every git dependency name a commit, never a branch or a tag.
- **The Independent JPEG Group's license**, allowed for `jpeg-encoder` alone, which `lightcraft-codecs` and `lightcraft-raw` use. It is permissive and asks only for the credit line that `NOTICE` gives.

Until release 0.19, `lightcraft-meta` used quick-xml 0.38, and two advisories against it (RUSTSEC-2026-0194 and RUSTSEC-2026-0195) were ignored as unreachable; the pin now has quick-xml 0.41, and the ignores are gone.

`exr` was once held at `=1.74.0`, because 1.74.1 and 1.74.2 depended on `pulp`, which brings in `paste`, an unmaintained crate (RUSTSEC-2024-0436). 1.74.3 dropped that dependency, so the workspace asks for 1.74.3 or later, and DWA-compressed OpenEXR files are read.

## Moving the pin

1. Pick a LightCraft commit on `main`, preferably a release, and read what changed in the eight crates since the current pin, and in its `docs/raw-parity.md` (which RAW formats and variants decode).
2. Replace the commit in all eight `lightcraft-*` lines of `[workspace.dependencies]` and build once (`cargo check --workspace`), so that Cargo records the new commit in `Cargo.lock`. Commit the lock file with the change.
3. Check what the new commit brings in. `cargo tree -p florastack-codecs -e normal,build` and `cargo tree -p florastack-raw -e normal,build` must not show a `-sys` crate, `cc` or `cmake` (at the current pin they show none), nor a LightCraft crate beyond those listed above (its engine, catalog, GPU and UI crates in particular); if a feature now needs one, turn it off or discuss it first (AGENTS.md, Pure Rust).
4. Run `cargo deny check`: a new git source (as `craft-libs` was) needs an `allow-git` entry and a line here, and a new advisory a fix or a reasoned ignore in `deny.toml` and `.cargo/audit.toml`.
5. Run `cargo xtask corpus --fixtures` and then `cargo xtask ci`. The codec tests read the PngSuite, TIFF, WebP and OpenEXR fixtures, and the RAW tests (`crates/raw/tests/corpus.rs`) one camera file per format, pinning the size, layout, color source and orientation each decodes to, so they catch a change in decoding. Such a change may be a fix: compare with LightCraft's `docs/raw-parity.md` before updating the expectation. Update the name that `LightCraftRaw` reports (`crates/raw/src/decoder.rs`) too.
6. For the browser build (roadmap 7.3), check the codecs and the RAW importer against its target: `rustup target add wasm32-unknown-unknown`, then `cargo check -p florastack-codecs -p florastack-raw --target wasm32-unknown-unknown`. CI doesn't run this yet: LightCraft's first five crates built for wasm32 at the current pin when it was chosen, but `florastack-codecs`, `florastack-raw` and the pipeline, develop and raster crates haven't been checked for that target.
7. Update the commit in `ATTRIBUTION.md`, `NOTICE` and this page.

## Vendoring or forking

The first build downloads LightCraft from GitHub into Cargo's git cache (`~/.cargo/git`). To build without network access, or if the repository goes away:

- **Vendor**: `cargo vendor` copies every dependency, LightCraft included, into a folder and prints the `[source]` configuration that points Cargo at it.
- **Fork**: push the pinned commit, plus any fix, to a repository you control, point the eight `git =` URLs at it, and add that URL to `allow-git` in `deny.toml`. Keep naming a `rev`.
- **Work on LightCraft locally**: a `[patch."https://github.com/storytold/lightcraft"]` section in the root `Cargo.toml` that points each crate at a local checkout (`path = "../lightcraft/crates/codecs"` and so on). Don't commit it.
