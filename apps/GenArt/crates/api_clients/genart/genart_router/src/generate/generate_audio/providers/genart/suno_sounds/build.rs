use enums::common::generation::common_audio_model::CommonAudioModel as CommonAudioModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_audio::audio_generation_draft_or_request::AudioGenerationDraftOrRequest;
use crate::generate::generate_audio::audio_generation_request::AudioGenerationRequest;
use crate::generate::generate_audio::generate_audio_request_builder::GenerateAudioRequestBuilder;
use crate::generate::generate_audio::providers::genart::build_common::build_genart_omni_audio_request;
use crate::generate::generate_audio::providers::genart::suno_sounds::request::GenArtSunoSoundsRequestState;

pub fn build_genart_suno_sounds(builder: GenerateAudioRequestBuilder) -> Result<AudioGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_audio_request(builder, CommonAudioModelEnum::SunoSounds)?;
  let state = GenArtSunoSoundsRequestState { request };
  Ok(AudioGenerationDraftOrRequest::Request(AudioGenerationRequest::GenArtSunoSounds(state)))
}
