use crate::core::commands::enqueue::generate_error::GenerateError;
use crate::core::commands::generate::generate_video::request::TauriGenerateVideoRequest;
use crate::core::commands::enqueue::task_enqueue_success::TaskEnqueueSuccess;
use crate::core::events::generation_events::common::GenerationModel;
use crate::core::state::app_env_configs::app_env_configs::AppEnvConfigs;
use genart_client::credentials::storyteller_credential_set::StorytellerCredentialSet;
use genart_router::api::audio_list_ref::AudioListRef;
use genart_router::api::character_list_ref::CharacterListRef;
use genart_router::api::router_video_model::RouterVideoModel;
use genart_router::api::image_list_ref::ImageListRef;
use genart_router::api::image_ref::ImageRef;
use genart_router::api::router_provider::RouterProvider;
use genart_router::api::video_list_ref::VideoListRef;
use genart_router::client::request_mismatch_mitigation_strategy::RequestMismatchMitigationStrategy;
use genart_router::client::router_genart_client::RouterGenArtClient;
use genart_router::client::router_client::RouterClient;
use genart_router::generate::generate_video::generate_video_request_builder::GenerateVideoRequestBuilder;
use genart_router::generate::generate_video::generate_video_response::GenerateVideoResponse;
use genart_router::generate::generate_video::video_generation_draft_or_request::VideoGenerationDraftOrRequest;
use enums::common::generation_provider::GenerationProvider;
use enums::tauri::tasks::task_type::TaskType;
use log::{error, info};

pub(super) async fn handle_genart_video_via_router(
  request: &TauriGenerateVideoRequest,
  app_env_configs: &AppEnvConfigs,
  creds: &StorytellerCredentialSet,
  model: RouterVideoModel,
  generation_model: GenerationModel,
) -> Result<TaskEnqueueSuccess, GenerateError> {
  let client = RouterClient::GenArt(RouterGenArtClient::new(
    app_env_configs.storyteller_host.clone(),
    creds.clone(),
  ));

  let start_frame = request.image_media_token.clone().map(ImageRef::MediaFileToken);
  let end_frame = request.end_frame_image_media_token.clone().map(ImageRef::MediaFileToken);

  let reference_images = request.reference_image_media_tokens.clone().map(ImageListRef::MediaFileTokens);
  let reference_videos = request.reference_video_media_tokens.clone().map(VideoListRef::MediaFileTokens);
  let reference_audio = request.reference_audio_media_tokens.clone().map(AudioListRef::MediaFileTokens);

  let reference_character_tokens = request.reference_character_tokens.clone().map(CharacterListRef::CharacterTokens);

  let router_request = GenerateVideoRequestBuilder {
    model,
    provider: RouterProvider::GenArt,
    prompt: request.prompt.clone(),
    start_frame,
    end_frame,
    reference_images,
    reference_videos,
    reference_audio,
    reference_character_tokens,
    resolution: request.resolution,
    aspect_ratio: request.aspect_ratio,
    bitrate: None,
    duration_seconds: request.duration_seconds,
    video_batch_count: request.video_batch_count,
    generate_audio: request.generate_audio,
    total_reference_video_input_seconds: None,
    request_mismatch_mitigation_strategy: RequestMismatchMitigationStrategy::PayMoreUpgrade,
    idempotency_token: None,
    negative_prompt: None,
  };

  info!("Building request for genart_router (v2 pipeline)...");
  let response = generate_via_v2(router_request, &client).await?;

  let job_id = response.get_genart_payload()
    .map(|p| p.inference_job_token.to_string())
    .ok_or(GenerateError::ResponseHadNoJobTokens)?;

  Ok(TaskEnqueueSuccess {
    task_type: TaskType::VideoGeneration,
    model: Some(generation_model),
    provider: GenerationProvider::GenArt,
    provider_job_id: Some(job_id),
    maybe_queue_status_url: None,
    maybe_prompt_token: None,
    maybe_queue_response_url: None,
  })
}

/// V2 pipeline: build2 → send_request (GenArt skips draft phase).
async fn generate_via_v2(
  router_request: GenerateVideoRequestBuilder,
  client: &RouterClient,
) -> Result<GenerateVideoResponse, GenerateError> {
  let draft_or_request = router_request.build2()?;

  let request = match draft_or_request {
    VideoGenerationDraftOrRequest::Request(r) => r,
    VideoGenerationDraftOrRequest::Draft(_) => {
      error!("Unexpected Draft variant for GenArt provider");
      return Err(GenerateError::NotYetImplemented("GenArt provider should not produce a draft request".to_string()));
    }
  };

  let response = request.send_request(client).await.map_err(|err| {
    error!("V2 failed to enqueue: {:?}", err);
    GenerateError::from(err)
  })?;

  info!("V2 successfully enqueued.");
  Ok(response)
}
