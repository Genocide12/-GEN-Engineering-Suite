use crate::core::genart_error::GenArtError;
use anyhow::anyhow;
use genart_router::errors::genart_router_error::GenArtRouterError;
use genart_router::errors::provider_error::ProviderError;
use base64::DecodeError;
use enums::common::generation_provider::GenerationProvider;
use enums::common::generation::common_model_type::CommonModelType;
use errors::AnyhowError;
use grok_consumer_client::error::grok_error::GrokError;
use midjourney_client::error::midjourney_error::MidjourneyError;
use openai_sora_client::error::sora_error::SoraError;
use genart_client::error::storyteller_error::StorytellerError;
use genart_router::errors::download_error::DownloadError;
use worldlabs_consumer_client::error::world_labs_error::WorldLabsError;
//use fal_client::error::fal_error_plus::FalErrorPlus;

#[derive(Debug)]
pub enum GenerateError {
  BadInput(BadInputReason),
  MissingCredentials(MissingCredentialsReason),
  ProviderFailure(ProviderFailureReason),

  /// We couldn't find a provider to dispatch the request to.
  NoProviderAvailable,
  
  /// We pulled out Fal (for now) - it's impacting build speeds. We'll add it in the future.
  FalNoLongerSupported,
  
  /// Wrong provider for the model
  BadProviderForModel {
    provider: GenerationProvider,
    model: CommonModelType,
  },

  /// If the response didn't contain job tokens to track.
  ResponseHadNoJobTokens,

  /// Issue with GenArt router downloads
  GenArtRouterDownloadError(DownloadError),

  /// A provider we don't support yet in GenArt "the Tauri app" part.
  GenArtRouterNotYetSupportedProvider(&'static str),

  /// There was a billing, credits, or payments issue.
  BillingIssue(BillingIssueReason),

  /// The feature is not yet implemented.
  NotYetImplemented(String),

  // Misc error buckets
  AnyhowError(AnyhowError),
  DecodeError(DecodeError),
  IoError(std::io::Error),
}

#[derive(Debug)]
pub enum BadInputReason {
  Base64DecodeError,
  BothImageMaskMediaTokenAndBytesSupplied,
  CannotDetermineImageMimeType,
  InvalidNumberOfInputImages {
    provided: u32,
    min: u32,
    max: u32,
  },
  InvalidNumberOfRequestedImages {
    requested: u32,
    min: u32,
    max: u32,
  },
  NoModelSpecified,
  RequiredSourceImageMaskNotProvided,
  RequiredSourceImageNotProvided,
  WrongImageArguments(String),
}

#[derive(Debug)]
pub enum MissingCredentialsReason {
  NeedsGrokCredentials,
  NeedsFalApiKey,
  NeedsMidjourneyCredentials,
  NeedsMidjourneyUserId,
  NeedsMidjourneyUserInfo,
  NeedsSoraCredentials,
  NeedsStorytellerCredentials,
  NeedsWorldLabsCredentials,
}

#[derive(Debug)]
pub struct BillingIssueReason {
  pub provider: BillingProvider,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum BillingProvider {
  GenArt,
  Fal,
  Kinovi,
  Midjourney,
  Sora,
}

#[derive(Debug)]
pub enum ProviderFailureReason {
  GrokError(GrokError),
  /// NB: The Grok client doesn't say why certain errors (eg. missing fields) happen, so we synthesize this.
  GrokJobEnqueueFailed,
  //Fal(FalErrorPlus),
  MidjourneyError(MidjourneyError),
  /// NB: The midjourney client doesn't categorize all errors, so we have to do so on our end.
  MidjourneyJobEnqueueFailed,
  SoraError(SoraError),
  StorytellerError(StorytellerError),
  WorldLabsError(WorldLabsError),
}

impl GenerateError {

  //
  // Bad input
  //

  pub fn both_image_mask_media_token_and_bytes_supplied() -> Self {
    Self::BadInput(BadInputReason::BothImageMaskMediaTokenAndBytesSupplied)
  }

  pub fn no_model_specified() -> Self {
    Self::BadInput(BadInputReason::NoModelSpecified)
  }

  pub fn required_source_image_mask_not_provided() -> Self {
    Self::BadInput(BadInputReason::RequiredSourceImageMaskNotProvided)
  }

  pub fn required_source_image_not_provided() -> Self {
    Self::BadInput(BadInputReason::RequiredSourceImageNotProvided)
  }

  //
  // Missing credentials
  //

  pub fn needs_fal_api_key() -> Self {
    Self::MissingCredentials(MissingCredentialsReason::NeedsFalApiKey)
  }

  pub fn needs_grok_credentials() -> Self {
    Self::MissingCredentials(MissingCredentialsReason::NeedsGrokCredentials)
  }

  pub fn needs_midjourney_credentials() -> Self {
    Self::MissingCredentials(MissingCredentialsReason::NeedsMidjourneyCredentials)
  }

  pub fn needs_sora_credentials() -> Self {
    Self::MissingCredentials(MissingCredentialsReason::NeedsSoraCredentials)
  }

  pub fn needs_storyteller_credentials() -> Self {
    Self::MissingCredentials(MissingCredentialsReason::NeedsStorytellerCredentials)
  }

  pub fn needs_worldlabs_credentials() -> Self {
    Self::MissingCredentials(MissingCredentialsReason::NeedsWorldLabsCredentials)
  }
}

impl From<AnyhowError> for GenerateError {
  fn from(value: AnyhowError) -> Self {
    Self::AnyhowError(value)
  }
}

impl From<GenArtError> for GenerateError {
  fn from(value: GenArtError) -> Self {
    match value {
      GenArtError::AnyhowError(e) => Self::AnyhowError(e),
      GenArtError::DecodeError(e) => Self::DecodeError(e),
      GenArtError::IoError(e) => Self::IoError(e),
      GenArtError::GrokError(e) => Self::ProviderFailure(ProviderFailureReason::GrokError(e)),
      GenArtError::StorytellerError(e) => Self::ProviderFailure(ProviderFailureReason::StorytellerError(e)),
      GenArtError::RwLockReadError => Self::AnyhowError(anyhow!("Lock read error")),
      GenArtError::RwLockWriteError => Self::AnyhowError(anyhow!("Lock write error")),
      GenArtError::MutexLockError => Self::AnyhowError(anyhow!("Mutex lock error")),
      GenArtError::ReqwestError(err) => Self::AnyhowError(anyhow!("Reqwest error: {:?}", err)),
      GenArtError::BadDownloadFilename { path } => Self::AnyhowError(anyhow!("Bad download file name: {:?}", path)),
      GenArtError::CannotDownloadFilePathAlreadyExists { path } => Self::AnyhowError(anyhow!("Cannot download already existing file: {:?}", path)),
    }
  }
}

//impl From<FalErrorPlus> for GenerateError {
//  fn from(value: FalErrorPlus) -> Self {
//    Self::ProviderFailure(ProviderFailureReason::Fal(value))
//  }
//}

impl From<GrokError> for GenerateError {
  fn from(value: GrokError) -> Self {
    Self::ProviderFailure(ProviderFailureReason::GrokError(value))
  }
}

impl From<MidjourneyError> for GenerateError {
  fn from(value: MidjourneyError) -> Self {
    Self::ProviderFailure(ProviderFailureReason::MidjourneyError(value))
  }
}

impl From<SoraError> for GenerateError {
  fn from(value: SoraError) -> Self {
    Self::ProviderFailure(ProviderFailureReason::SoraError(value))
  }
}

impl From<StorytellerError> for GenerateError {
  fn from(value: StorytellerError) -> Self {
    Self::ProviderFailure(ProviderFailureReason::StorytellerError(value))
  }
}

impl From<WorldLabsError> for GenerateError {
  fn from(value: WorldLabsError) -> Self {
    Self::ProviderFailure(ProviderFailureReason::WorldLabsError(value))
  }
}

impl From<GenArtRouterError> for GenerateError {
  fn from(value: GenArtRouterError) -> Self {
    match value {
      GenArtRouterError::Client(e) => Self::BadInput(BadInputReason::WrongImageArguments(e.to_string())),
      GenArtRouterError::Download(e) => Self::GenArtRouterDownloadError(e),
      GenArtRouterError::InvalidInput(msg) => Self::BadInput(BadInputReason::WrongImageArguments(msg)),
      GenArtRouterError::ProviderBillingError(err) => {
        let provider = match err {
          ProviderError::Midjourney(_) | ProviderError::MidjourneySubscriptionRequired(_) | ProviderError::MidjourneySubmitRejected(_) => BillingProvider::Midjourney,
          ProviderError::Fal(_) => BillingProvider::Fal,
          ProviderError::KinoviWeb(_) => BillingProvider::Kinovi,
          ProviderError::Storyteller(_) => BillingProvider::GenArt,
          ProviderError::GmiCloud(_) => BillingProvider::GenArt,
          ProviderError::Grok(_) => BillingProvider::GenArt,
          ProviderError::WorldLabs(_) => BillingProvider::GenArt,
        };
        Self::BillingIssue(BillingIssueReason { provider })
      },
      GenArtRouterError::Provider(ProviderError::Midjourney(e)) => Self::from(e),
      GenArtRouterError::Provider(ProviderError::MidjourneySubscriptionRequired(message) | ProviderError::MidjourneySubmitRejected(message)) => Self::BadInput(BadInputReason::WrongImageArguments(message)),
      GenArtRouterError::Provider(ProviderError::Storyteller(e)) => Self::ProviderFailure(ProviderFailureReason::StorytellerError(e)),
      GenArtRouterError::Provider(ProviderError::Fal(_)) => Self::FalNoLongerSupported,
      GenArtRouterError::Provider(ProviderError::GmiCloud(_)) => Self::GenArtRouterNotYetSupportedProvider("gmicloud"),
      GenArtRouterError::Provider(ProviderError::Grok(_)) => Self::GenArtRouterNotYetSupportedProvider("grok_api"),
      GenArtRouterError::Provider(ProviderError::KinoviWeb(_)) => Self::GenArtRouterNotYetSupportedProvider("kinovi_web"),
      // NB: the desktop app reaches World Labs through the GenArt backend; the router's
      // direct World Labs provider isn't used here.
      GenArtRouterError::Provider(ProviderError::WorldLabs(_)) => Self::GenArtRouterNotYetSupportedProvider("world_labs"),
      GenArtRouterError::UnsupportedModel(model) => Self::NotYetImplemented(format!("Unsupported model: {}", model)),
      GenArtRouterError::UnsupportedProviderAndModelForNewApi(message) => Self::GenArtRouterNotYetSupportedProvider("unsupported model for new router API"),
    }
  }
}
