//! What a job is doing ([`Stage`]): every stage any command's job goes through, so that a client that shows them in
//! another language can have them all.

macro_rules! stages {
    ($($variant:ident = $title:literal),+ $(,)?) => {
        /// A part of a job, as its progress names it ([`Progress::stage`](super::Progress::stage)).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Stage {
            $(#[doc = $title] $variant),+
        }

        impl Stage {
            /// Every stage.
            pub const ALL: &'static [Stage] = &[$(Stage::$variant),+];

            /// Its name in English, in sentence case, as progress and events give it.
            pub const fn title(self) -> &'static str {
                match self {
                    $(Stage::$variant => $title),+
                }
            }
        }
    };
}

stages! {
    AligningArrivingFrames = "Aligning arriving frames",
    AligningFrames = "Aligning frames",
    CapturingFramesAndUpdatingPreview = "Capturing frames and updating preview",
    CheckingFrames = "Checking frames",
    CheckingTheModel = "Checking the model",
    ChoosingDetail = "Choosing detail",
    ChoosingTheMaster = "Choosing the master",
    ComparingFrames = "Comparing frames",
    Compositing = "Compositing",
    CroppingFrames = "Cropping frames",
    Encoding = "Encoding",
    FindingDustAndHotPixels = "Finding dust and hot pixels",
    FindingFiles = "Finding files",
    Finishing = "Finishing",
    ListingFiles = "Listing files",
    LoadingTheAIModel = "Loading the AI model",
    LoadingTheSource = "Loading the source",
    LoadingTheSources = "Loading the sources",
    MakingPreviews = "Making previews",
    Mapping = "Mapping",
    MeasuringCompression = "Measuring compression",
    MeasuringFocus = "Measuring focus",
    MeasuringScales = "Measuring scales",
    OrderingTheStack = "Ordering the stack",
    PaintingStrokes = "Painting strokes",
    PreparingAndPublishingFiles = "Preparing and publishing files",
    ProcessingStackQueue = "Processing stack queue",
    Reading = "Reading",
    ReadingFrames = "Reading frames",
    ReadingTheImage = "Reading the image",
    ReadingTheMask = "Reading the mask",
    Rendering = "Rendering",
    ReproducingExport = "Reproducing export",
    Selecting = "Selecting",
    ShootingAndStackingPreviews = "Shooting and stacking previews",
    ShowingTheThreshold = "Showing the threshold",
    StackingFrames = "Stacking frames",
    StackingSlabs = "Stacking slabs",
    StackingTheSlabs = "Stacking the slabs",
    TestingTheGPU = "Testing the GPU",
    Writing = "Writing",
    WritingTheMask = "Writing the mask",
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_stages_have_the_same_title() {
        let titles: std::collections::BTreeSet<&str> = Stage::ALL.iter().map(|s| s.title()).collect();
        assert_eq!(titles.len(), Stage::ALL.len());
    }
}
