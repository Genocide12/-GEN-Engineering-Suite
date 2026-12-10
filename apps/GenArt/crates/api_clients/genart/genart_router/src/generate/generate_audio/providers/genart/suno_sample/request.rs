use genart_api_defs::omni_gen::cost_and_generate_requests::omni_gen_audio_cost_and_generate_request::OmniGenAudioCostAndGenerateRequest;

use crate::client::router_genart_client::RouterGenArtClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_audio::generate_audio_response::GenerateAudioResponse;
use crate::generate::generate_audio::providers::genart::request_common::send_genart_omni_audio_request;

#[derive(Clone, Debug)]
pub struct GenArtSunoSampleRequestState {
  pub request: OmniGenAudioCostAndGenerateRequest,
}

impl GenArtSunoSampleRequestState {
  pub async fn send(&self, client: &RouterGenArtClient) -> Result<GenerateAudioResponse, GenArtRouterError> {
    send_genart_omni_audio_request(&self.request, client).await
  }
}

#[cfg(test)]
mod tests {
  use genart_client::credentials::storyteller_credential_set::StorytellerCredentialSet;
  use genart_client::utils::api_host::ApiHost;
  use tokens::tokens::media_files::MediaFileToken;

  use crate::api::audio_list_ref::AudioListRef;
  use crate::api::router_audio_model::RouterAudioModel;
  use crate::api::router_provider::RouterProvider;
  use crate::client::router_genart_client::RouterGenArtClient;
  use crate::client::router_client::RouterClient;
  use crate::generate::generate_audio::audio_generation_draft_or_request::AudioGenerationDraftOrRequest;
  use crate::generate::generate_audio::generate_audio_request_builder::GenerateAudioRequestBuilder;
  use crate::generate::generate_audio::generate_audio_response::GenerateAudioResponse;

  /// Replace with a real uploaded audio media token before running.
  /// (test_data doesn't have a production audio media token yet.)
  const AUDIO_MEDIA_TOKEN: &str = "m_replace_with_uploaded_audio_token";

  #[tokio::test]
  #[ignore] // sends a real generation to the GenArt backend, incurs cost
  async fn sample_uploaded_audio() {
    let response = run_pipeline(GenerateAudioRequestBuilder {
      model: RouterAudioModel::SunoSample,
      provider: RouterProvider::GenArt,
      prompt: Some("Mystical RPG adventure, make it have a grand climax".to_string()),
      style_prompt: Some("Fantasy video game score".to_string()),
      is_instrumental: Some(true),
      audio_references: Some(AudioListRef::MediaFileTokens(vec![
        MediaFileToken::new(AUDIO_MEDIA_TOKEN.to_string()),
      ])),
      ..Default::default()
    }).await;
    assert!(matches!(response, GenerateAudioResponse::GenArt(_)));
    assert_eq!(1, 2, "Inspect output above");
  }

  // ── Helpers ──

  fn get_genart_client() -> RouterClient {
    let cookies = std::fs::read_to_string("/Users/bt/GenArt/credentials/genart_cookies.txt")
      .expect("Failed to read genart cookies");
    let cookies = cookies.trim().to_string();
    let credentials = StorytellerCredentialSet::parse_multi_cookie_header(&cookies)
      .expect("Failed to parse cookies")
      .expect("No credentials found");
    RouterClient::GenArt(RouterGenArtClient::new(ApiHost::Storyteller, credentials))
  }

  async fn run_pipeline(builder: GenerateAudioRequestBuilder) -> GenerateAudioResponse {
    let client = get_genart_client();

    let draft_or_request = builder.build2().expect("build2 should succeed");
    let request = match draft_or_request {
      AudioGenerationDraftOrRequest::Request(r) => r,
      _ => panic!("expected Request variant (GenArt skips draft)"),
    };

    let response = request.send_request(&client).await.expect("send_request should succeed");

    match &response {
      GenerateAudioResponse::GenArt(p) => {
        println!("inference_job_token={:?}", p.inference_job_token);
        println!("all_inference_job_tokens={:?}", p.all_inference_job_tokens);
      }
      other => println!("response: {:?}", other),
    }

    response
  }
}
