use worldlabs_api_client::pricing::check_pricing::InputType;

use crate::generate::generate_splat::providers::genart::cost_common::{
  genart_splat_cost_estimate, derive_input_type_for_pricing, GenArtSplatPriceTable,
};
use crate::generate::generate_splat::providers::genart::marble_1p1_plus::request::GenArtMarble1p1PlusRequestState;
use crate::generate::generate_splat::splat_generation_cost_estimate::SplatGenerationCostEstimate;

const PRICES: GenArtSplatPriceTable = GenArtSplatPriceTable {
  image_panorama: 312,
  text: 321,
  image_non_panorama: 321,
  multi_image: 323,
  video: 323,
};

/// Marble 1.1 Plus via GenArt is flat priced by input type.
#[derive(Clone, Debug)]
pub struct GenArtMarble1p1PlusCostState {
  pub input_type: InputType,
}

impl GenArtMarble1p1PlusCostState {
  pub fn from_request(request: &GenArtMarble1p1PlusRequestState) -> Self {
    Self { input_type: derive_input_type_for_pricing(&request.request) }
  }

  pub fn estimate_cost(&self) -> SplatGenerationCostEstimate {
    genart_splat_cost_estimate(PRICES.cost_in_usd_cents(self.input_type))
  }
}

#[cfg(test)]
mod tests {
  use tokens::tokens::media_files::MediaFileToken;

  use crate::api::image_list_ref::ImageListRef;
  use crate::api::router_provider::RouterProvider;
  use crate::api::router_splat_model::RouterSplatModel;
  use crate::api::video_ref::VideoRef;
  use crate::generate::generate_splat::generate_splat_request_builder::GenerateSplatRequestBuilder;

  #[test]
  fn text_is_321_cents() {
    assert_eq!(estimate_usd_cents(text_builder()), 321);
  }

  #[test]
  fn single_image_is_321_cents() {
    assert_eq!(estimate_usd_cents(single_image_builder(false)), 321);
  }

  #[test]
  fn panoramic_image_is_312_cents() {
    assert_eq!(estimate_usd_cents(single_image_builder(true)), 312);
  }

  #[test]
  fn multi_image_is_323_cents() {
    assert_eq!(estimate_usd_cents(multi_image_builder()), 323);
  }

  #[test]
  fn video_is_323_cents() {
    assert_eq!(estimate_usd_cents(video_builder()), 323);
  }

  // ── Helpers ──

  fn base_builder() -> GenerateSplatRequestBuilder {
    GenerateSplatRequestBuilder {
      model: RouterSplatModel::Marble1p1Plus,
      provider: RouterProvider::GenArt,
      ..Default::default()
    }
  }

  fn text_builder() -> GenerateSplatRequestBuilder {
    GenerateSplatRequestBuilder {
      prompt: Some("a cozy cabin in the snowy mountains".to_string()),
      ..base_builder()
    }
  }

  fn single_image_builder(is_panoramic: bool) -> GenerateSplatRequestBuilder {
    GenerateSplatRequestBuilder {
      reference_images: Some(ImageListRef::MediaFileTokens(vec![
        MediaFileToken::new("mf_image_1".to_string()),
      ])),
      is_panoramic: Some(is_panoramic),
      ..base_builder()
    }
  }

  fn multi_image_builder() -> GenerateSplatRequestBuilder {
    GenerateSplatRequestBuilder {
      reference_images: Some(ImageListRef::MediaFileTokens(vec![
        MediaFileToken::new("mf_image_1".to_string()),
        MediaFileToken::new("mf_image_2".to_string()),
      ])),
      ..base_builder()
    }
  }

  fn video_builder() -> GenerateSplatRequestBuilder {
    GenerateSplatRequestBuilder {
      reference_video: Some(VideoRef::MediaFileToken(MediaFileToken::new("mf_video".to_string()))),
      ..base_builder()
    }
  }

  fn estimate_usd_cents(builder: GenerateSplatRequestBuilder) -> u64 {
    builder.build2()
      .expect("build should succeed")
      .estimate_cost()
      .expect("estimate should succeed")
      .cost_in_usd_cents
      .expect("cost should be present")
  }
}
