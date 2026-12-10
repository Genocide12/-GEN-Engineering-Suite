use enums::common::generation::common_image_model::CommonImageModel as CommonImageModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_image::generate_image_request_builder::GenerateImageRequestBuilder;
use crate::generate::generate_image::image_generation_draft_or_request::ImageGenerationDraftOrRequest;
use crate::generate::generate_image::image_generation_request::ImageGenerationRequest;
use crate::generate::generate_image::providers::genart::angle_validation::require_at_least_one_image_input;
use crate::generate::generate_image::providers::genart::build_common::build_genart_omni_image_request;
use crate::generate::generate_image::providers::genart::qwen_edit_2511_angles::request::GenArtQwenEdit2511AnglesRequestState;

pub fn build_genart_qwen_edit_2511_angles(
  builder: GenerateImageRequestBuilder,
) -> Result<ImageGenerationDraftOrRequest, GenArtRouterError> {
  require_at_least_one_image_input(&builder.image_inputs)?;
  let request = build_genart_omni_image_request(builder, CommonImageModelEnum::QwenEdit2511Angles)?;
  Ok(ImageGenerationDraftOrRequest::Request(
    ImageGenerationRequest::GenArtQwenEdit2511Angles(GenArtQwenEdit2511AnglesRequestState { request }),
  ))
}
