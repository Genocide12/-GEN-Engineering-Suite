use enums::common::generation::common_image_model::CommonImageModel as CommonImageModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;
use crate::generate::generate_image::image_generation_draft_or_request::ImageGenerationDraftOrRequest;
use crate::generate::generate_image::image_generation_request::ImageGenerationRequest;
use crate::generate::generate_image::providers::genart::build_common::build_genart_omni_image_request;
use crate::generate::generate_image::providers::genart::seedream_5p0_pro_ultra::request::GenArtSeedream5p0ProUltraRequestState;

pub fn build_genart_seedream_5p0_pro_ultra(
  builder: GenerateImageRequestBuilder,
) -> Result<ImageGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_image_request(builder, CommonImageModelEnum::Seedream5p0ProUltra)?;
  Ok(ImageGenerationDraftOrRequest::Request(
    ImageGenerationRequest::GenArtSeedream5p0ProUltra(GenArtSeedream5p0ProUltraRequestState { request }),
  ))
}
