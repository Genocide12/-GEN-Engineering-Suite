use enums::common::generation::common_splat_model::CommonSplatModel as CommonSplatModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_splat::generate_splat_request_builder::GenerateSplatRequestBuilder;
use crate::generate::generate_splat::providers::genart::build_common::build_genart_omni_splat_request;
use crate::generate::generate_splat::providers::genart::marble_1p1_plus::request::GenArtMarble1p1PlusRequestState;
use crate::generate::generate_splat::splat_generation_draft_or_request::SplatGenerationDraftOrRequest;
use crate::generate::generate_splat::splat_generation_request::SplatGenerationRequest;

pub fn build_genart_marble_1p1_plus(builder: GenerateSplatRequestBuilder) -> Result<SplatGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_splat_request(builder, CommonSplatModelEnum::Marble1p1Plus)?;
  let state = GenArtMarble1p1PlusRequestState { request };
  Ok(SplatGenerationDraftOrRequest::Request(SplatGenerationRequest::GenArtMarble1p1Plus(state)))
}
