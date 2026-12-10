use enums::common::generation::common_image_model::CommonImageModel as CommonImageModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;
use crate::generate::generate_image::image_generation_draft_or_request::ImageGenerationDraftOrRequest;
use crate::generate::generate_image::image_generation_request::ImageGenerationRequest;
use crate::generate::generate_image::providers::genart::build_common::build_genart_omni_image_request;
use crate::generate::generate_image::providers::genart::nano_banana_pro::request::GenArtNanoBananaProRequestState;

pub fn build_genart_nano_banana_pro(
  builder: GenerateImageRequestBuilder,
) -> Result<ImageGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_image_request(builder, CommonImageModelEnum::NanoBananaPro)?;
  Ok(ImageGenerationDraftOrRequest::Request(
    ImageGenerationRequest::GenArtNanoBananaPro(GenArtNanoBananaProRequestState { request }),
  ))
}
