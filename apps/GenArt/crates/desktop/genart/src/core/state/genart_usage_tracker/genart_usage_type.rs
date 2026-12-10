

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GenArtUsageType {
  TextToResult,
  ImageToResult,
  Other,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GenArtUsagePage {
  ImagePage,
  VideoPage,
  EditPage,
  StagePage,
  ObjectPage,
  OtherPage,
}
