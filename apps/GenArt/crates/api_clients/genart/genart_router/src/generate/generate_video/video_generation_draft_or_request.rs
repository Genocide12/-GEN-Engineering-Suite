use crate::api::router_provider::RouterProvider;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::video_generation_cost_estimate::VideoGenerationCostEstimate;
use crate::generate::generate_video::video_generation_draft::VideoGenerationDraftRequest;
use crate::generate::generate_video::video_generation_request::VideoGenerationRequest;

#[derive(Debug, Clone)]
pub enum VideoGenerationDraftOrRequest {
  Draft(VideoGenerationDraftRequest),
  Request(VideoGenerationRequest),
}

impl VideoGenerationDraftOrRequest {

  pub fn get_provider(&self) -> RouterProvider {
    match self {
      Self::Draft(draft) => draft.get_provider(),
      Self::Request(request) => request.get_provider(),
    }
  }

  pub fn estimate_cost(&self) -> Result<VideoGenerationCostEstimate, GenArtRouterError> {
    match self {
      VideoGenerationDraftOrRequest::Draft(draft) => draft.estimate_cost(),
      VideoGenerationDraftOrRequest::Request(request) => request.estimate_cost(),
    }
  }
}