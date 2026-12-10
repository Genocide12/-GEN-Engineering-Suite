use crate::generate::generate_image::providers::fal::gpt_image_2p6_and_seedream_5p5::GptImage2p6OrSeedream5p5Request;
use crate::generate::generate_image::providers::midjourney::request::MidjourneyRequestState;
use crate::generate::generate_image::providers::midjourney::cost::MidjourneyCostState;
use crate::api::router_provider::RouterProvider;
use crate::client::router_client::RouterClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_image::generate_image_response::GenerateImageResponse;
use crate::generate::generate_image::image_generation_cost_estimate::ImageGenerationCostEstimate;
use crate::generate::generate_image::providers::genart::flux_1_dev::cost::GenArtFlux1DevCostState;
use crate::generate::generate_image::providers::genart::flux_1_dev::request::GenArtFlux1DevRequestState;
use crate::generate::generate_image::providers::genart::flux_1_schnell::cost::GenArtFlux1SchnellCostState;
use crate::generate::generate_image::providers::genart::flux_1_schnell::request::GenArtFlux1SchnellRequestState;
use crate::generate::generate_image::providers::genart::flux_2_lora_angles::cost::GenArtFlux2LoraAnglesCostState;
use crate::generate::generate_image::providers::genart::flux_2_lora_angles::request::GenArtFlux2LoraAnglesRequestState;
use crate::generate::generate_image::providers::genart::flux_pro_1p1::cost::GenArtFluxPro1p1CostState;
use crate::generate::generate_image::providers::genart::flux_pro_1p1::request::GenArtFluxPro1p1RequestState;
use crate::generate::generate_image::providers::genart::flux_pro_1p1_ultra::cost::GenArtFluxPro1p1UltraCostState;
use crate::generate::generate_image::providers::genart::flux_pro_1p1_ultra::request::GenArtFluxPro1p1UltraRequestState;
use crate::generate::generate_image::providers::genart::gpt_image_1::cost::GenArtGptImage1CostState;
use crate::generate::generate_image::providers::genart::gpt_image_1::request::GenArtGptImage1RequestState;
use crate::generate::generate_image::providers::genart::gpt_image_1p5::cost::GenArtGptImage1p5CostState;
use crate::generate::generate_image::providers::genart::gpt_image_1p5::request::GenArtGptImage1p5RequestState;
use crate::generate::generate_image::providers::genart::gpt_image_2::cost::GenArtGptImage2CostState;
use crate::generate::generate_image::providers::genart::gpt_image_2::request::GenArtGptImage2RequestState;
use crate::generate::generate_image::providers::genart::gpt_image_2p5_flare::cost::GenArtGptImage2p5FlareCostState;
use crate::generate::generate_image::providers::genart::gpt_image_2p5_flare::request::GenArtGptImage2p5FlareRequestState;
use crate::generate::generate_image::providers::genart::gpt_image_2p5_sunburst::cost::GenArtGptImage2p5SunburstCostState;
use crate::generate::generate_image::providers::genart::gpt_image_2p5_sunburst::request::GenArtGptImage2p5SunburstRequestState;
use crate::generate::generate_image::providers::genart::midjourney_7::cost::GenArtMidjourney7CostState;
use crate::generate::generate_image::providers::genart::midjourney_7::request::GenArtMidjourney7RequestState;
use crate::generate::generate_image::providers::genart::midjourney_7_niji::cost::GenArtMidjourney7NijiCostState;
use crate::generate::generate_image::providers::genart::midjourney_7_niji::request::GenArtMidjourney7NijiRequestState;
use crate::generate::generate_image::providers::genart::midjourney_8::cost::GenArtMidjourney8CostState;
use crate::generate::generate_image::providers::genart::midjourney_8::request::GenArtMidjourney8RequestState;
use crate::generate::generate_image::providers::genart::nano_banana::cost::GenArtNanoBananaCostState;
use crate::generate::generate_image::providers::genart::nano_banana::request::GenArtNanoBananaRequestState;
use crate::generate::generate_image::providers::genart::nano_banana_2::cost::GenArtNanoBanana2CostState;
use crate::generate::generate_image::providers::genart::nano_banana_2::request::GenArtNanoBanana2RequestState;
use crate::generate::generate_image::providers::genart::replicate_nano_banana::GenArtReplicateNanoBananaRequest;
use crate::generate::generate_image::providers::genart::nano_banana_pro::cost::GenArtNanoBananaProCostState;
use crate::generate::generate_image::providers::genart::nano_banana_pro::request::GenArtNanoBananaProRequestState;
use crate::generate::generate_image::providers::genart::qwen_edit_2511_angles::cost::GenArtQwenEdit2511AnglesCostState;
use crate::generate::generate_image::providers::genart::qwen_edit_2511_angles::request::GenArtQwenEdit2511AnglesRequestState;
use crate::generate::generate_image::providers::genart::seedream_4::cost::GenArtSeedream4CostState;
use crate::generate::generate_image::providers::genart::seedream_4::request::GenArtSeedream4RequestState;
use crate::generate::generate_image::providers::genart::seedream_4p5::cost::GenArtSeedream4p5CostState;
use crate::generate::generate_image::providers::genart::seedream_4p5::request::GenArtSeedream4p5RequestState;
use crate::generate::generate_image::providers::genart::seedream_5_lite::cost::GenArtSeedream5LiteCostState;
use crate::generate::generate_image::providers::genart::seedream_5_lite::request::GenArtSeedream5LiteRequestState;
use crate::generate::generate_image::providers::genart::seedream_5p0_pro::cost::GenArtSeedream5p0ProCostState;
use crate::generate::generate_image::providers::genart::seedream_5p0_pro::request::GenArtSeedream5p0ProRequestState;
use crate::generate::generate_image::providers::genart::seedream_5p0_pro_ultra::cost::GenArtSeedream5p0ProUltraCostState;
use crate::generate::generate_image::providers::genart::seedream_5p0_pro_ultra::request::GenArtSeedream5p0ProUltraRequestState;
use crate::generate::generate_image::providers::fal::flux_1_dev::cost::FalFlux1DevCostState;
use crate::generate::generate_image::providers::fal::flux_1_dev::request::FalFlux1DevRequestState;
use crate::generate::generate_image::providers::fal::flux_1_schnell::cost::FalFlux1SchnellCostState;
use crate::generate::generate_image::providers::fal::flux_1_schnell::request::FalFlux1SchnellRequestState;
use crate::generate::generate_image::providers::fal::flux_2_lora_angles::cost::FalFlux2LoraAnglesCostState;
use crate::generate::generate_image::providers::fal::flux_2_lora_angles::request::FalFlux2LoraAnglesRequestState;
use crate::generate::generate_image::providers::fal::flux_pro_1p1::cost::FalFluxPro1p1CostState;
use crate::generate::generate_image::providers::fal::flux_pro_1p1::request::FalFluxPro1p1RequestState;
use crate::generate::generate_image::providers::fal::flux_pro_1p1_ultra::cost::FalFluxPro1p1UltraCostState;
use crate::generate::generate_image::providers::fal::flux_pro_1p1_ultra::request::FalFluxPro1p1UltraRequestState;
use crate::generate::generate_image::providers::fal::gpt_image_1::cost::FalGptImage1CostState;
use crate::generate::generate_image::providers::fal::gpt_image_1::request::FalGptImage1RequestState;
use crate::generate::generate_image::providers::fal::gpt_image_1p5::cost::FalGptImage1p5CostState;
use crate::generate::generate_image::providers::fal::gpt_image_1p5::request::FalGptImage1p5RequestState;
use crate::generate::generate_image::providers::fal::gpt_image_2::cost::FalGptImage2CostState;
use crate::generate::generate_image::providers::fal::gpt_image_2::request::FalGptImage2RequestState;
use crate::generate::generate_image::providers::fal::gpt_image_2p5_flare::cost::FalGptImage2p5FlareCostState;
use crate::generate::generate_image::providers::fal::gpt_image_2p5_flare::request::FalGptImage2p5FlareRequestState;
use crate::generate::generate_image::providers::fal::gpt_image_2p5_sunburst::cost::FalGptImage2p5SunburstCostState;
use crate::generate::generate_image::providers::fal::gpt_image_2p5_sunburst::request::FalGptImage2p5SunburstRequestState;
use crate::generate::generate_image::providers::fal::nano_banana::cost::FalNanoBananaCostState;
use crate::generate::generate_image::providers::fal::nano_banana::request::FalNanoBananaRequestState;
use crate::generate::generate_image::providers::fal::nano_banana_2::cost::FalNanoBanana2CostState;
use crate::generate::generate_image::providers::fal::nano_banana_2::request::FalNanoBanana2RequestState;
use crate::generate::generate_image::providers::fal::nano_banana_pro::cost::FalNanoBananaProCostState;
use crate::generate::generate_image::providers::fal::nano_banana_pro::request::FalNanoBananaProRequestState;
use crate::generate::generate_image::providers::fal::qwen_edit_2511_angles::cost::FalQwenEdit2511AnglesCostState;
use crate::generate::generate_image::providers::fal::qwen_edit_2511_angles::request::FalQwenEdit2511AnglesRequestState;
use crate::generate::generate_image::providers::fal::seedream_4::cost::FalSeedream4CostState;
use crate::generate::generate_image::providers::fal::seedream_4::request::FalSeedream4RequestState;
use crate::generate::generate_image::providers::fal::seedream_4p5::cost::FalSeedream4p5CostState;
use crate::generate::generate_image::providers::fal::seedream_4p5::request::FalSeedream4p5RequestState;
use crate::generate::generate_image::providers::fal::seedream_5_lite::cost::FalSeedream5LiteCostState;
use crate::generate::generate_image::providers::fal::seedream_5_lite::request::FalSeedream5LiteRequestState;
use crate::generate::generate_image::providers::kinovi::midjourney_7::cost::KinoviMidjourney7CostState;
use crate::generate::generate_image::providers::kinovi::midjourney_7::request::KinoviMidjourney7RequestState;
use crate::generate::generate_image::providers::kinovi::midjourney_7_niji::cost::KinoviMidjourney7NijiCostState;
use crate::generate::generate_image::providers::kinovi::midjourney_7_niji::request::KinoviMidjourney7NijiRequestState;
use crate::generate::generate_image::providers::kinovi::midjourney_8::cost::KinoviMidjourney8CostState;
use crate::generate::generate_image::providers::kinovi::midjourney_8::request::KinoviMidjourney8RequestState;
use crate::generate::generate_image::providers::kinovi::seedream_5p0_pro::cost::KinoviSeedream5p0ProCostState;
use crate::generate::generate_image::providers::kinovi::seedream_5p0_pro::request::KinoviSeedream5p0ProRequestState;

#[derive(Clone, Debug)]
pub enum ImageGenerationRequest {
  GptImage2p6OrSeedream5p5(GptImage2p6OrSeedream5p5Request),
  MidjourneyRequest(MidjourneyRequestState),
  // ── GenArt provider (omni-gen image endpoint) ──
  GenArtFlux1Dev(GenArtFlux1DevRequestState),
  GenArtFlux1Schnell(GenArtFlux1SchnellRequestState),
  GenArtFluxPro1p1(GenArtFluxPro1p1RequestState),
  GenArtFluxPro1p1Ultra(GenArtFluxPro1p1UltraRequestState),
  GenArtGptImage1(GenArtGptImage1RequestState),
  GenArtGptImage1p5(GenArtGptImage1p5RequestState),
  GenArtGptImage2(GenArtGptImage2RequestState),
  GenArtGptImage2p5Flare(GenArtGptImage2p5FlareRequestState),
  GenArtGptImage2p5Sunburst(GenArtGptImage2p5SunburstRequestState),
  GenArtNanoBanana(GenArtNanoBananaRequestState),
  GenArtNanoBanana2(GenArtNanoBanana2RequestState),
  GenArtReplicateNanoBanana(GenArtReplicateNanoBananaRequest),
  GenArtNanoBananaPro(GenArtNanoBananaProRequestState),
  GenArtSeedream4(GenArtSeedream4RequestState),
  GenArtSeedream4p5(GenArtSeedream4p5RequestState),
  GenArtSeedream5Lite(GenArtSeedream5LiteRequestState),
  GenArtSeedream5p0Pro(GenArtSeedream5p0ProRequestState),
  GenArtSeedream5p0ProUltra(GenArtSeedream5p0ProUltraRequestState),
  GenArtQwenEdit2511Angles(GenArtQwenEdit2511AnglesRequestState),
  GenArtFlux2LoraAngles(GenArtFlux2LoraAnglesRequestState),
  GenArtMidjourney7(GenArtMidjourney7RequestState),
  GenArtMidjourney7Niji(GenArtMidjourney7NijiRequestState),
  GenArtMidjourney8(GenArtMidjourney8RequestState),

  // ── Fal provider ──
  FalFlux1Dev(FalFlux1DevRequestState),
  FalFlux1Schnell(FalFlux1SchnellRequestState),
  FalFluxPro1p1(FalFluxPro1p1RequestState),
  FalFluxPro1p1Ultra(FalFluxPro1p1UltraRequestState),
  FalGptImage1(FalGptImage1RequestState),
  FalGptImage1p5(FalGptImage1p5RequestState),
  FalGptImage2(FalGptImage2RequestState),
  FalGptImage2p5Flare(FalGptImage2p5FlareRequestState),
  FalGptImage2p5Sunburst(FalGptImage2p5SunburstRequestState),
  FalNanoBanana(FalNanoBananaRequestState),
  FalNanoBanana2(FalNanoBanana2RequestState),
  FalNanoBananaPro(FalNanoBananaProRequestState),
  FalSeedream4(FalSeedream4RequestState),
  FalSeedream4p5(FalSeedream4p5RequestState),
  FalSeedream5Lite(FalSeedream5LiteRequestState),
  FalQwenEdit2511Angles(FalQwenEdit2511AnglesRequestState),
  FalFlux2LoraAngles(FalFlux2LoraAnglesRequestState),

  // ── Kinovi / KinoviWeb provider (Midjourney + Seedream image generation) ──
  KinoviMidjourney7(KinoviMidjourney7RequestState),
  KinoviMidjourney7Niji(KinoviMidjourney7NijiRequestState),
  KinoviMidjourney8(KinoviMidjourney8RequestState),
  KinoviSeedream5p0Pro(KinoviSeedream5p0ProRequestState),
}

impl ImageGenerationRequest {
  pub fn get_provider(&self) -> RouterProvider {
    match self {
      Self::GptImage2p6OrSeedream5p5(request) => request.provider(),
      Self::MidjourneyRequest(_) => RouterProvider::Midjourney,
      Self::GenArtFlux1Dev(_) => RouterProvider::GenArt,
      Self::GenArtFlux1Schnell(_) => RouterProvider::GenArt,
      Self::GenArtFluxPro1p1(_) => RouterProvider::GenArt,
      Self::GenArtFluxPro1p1Ultra(_) => RouterProvider::GenArt,
      Self::GenArtGptImage1(_) => RouterProvider::GenArt,
      Self::GenArtGptImage1p5(_) => RouterProvider::GenArt,
      Self::GenArtGptImage2(_) => RouterProvider::GenArt,
      Self::GenArtGptImage2p5Flare(_) => RouterProvider::GenArt,
      Self::GenArtGptImage2p5Sunburst(_) => RouterProvider::GenArt,
      Self::GenArtNanoBanana(_) => RouterProvider::GenArt,
      Self::GenArtNanoBanana2(_) => RouterProvider::GenArt,
      Self::GenArtReplicateNanoBanana(_) => RouterProvider::GenArt,
      Self::GenArtNanoBananaPro(_) => RouterProvider::GenArt,
      Self::GenArtSeedream4(_) => RouterProvider::GenArt,
      Self::GenArtSeedream4p5(_) => RouterProvider::GenArt,
      Self::GenArtSeedream5Lite(_) => RouterProvider::GenArt,
      Self::GenArtSeedream5p0Pro(_) => RouterProvider::GenArt,
      Self::GenArtSeedream5p0ProUltra(_) => RouterProvider::GenArt,
      Self::GenArtQwenEdit2511Angles(_) => RouterProvider::GenArt,
      Self::GenArtFlux2LoraAngles(_) => RouterProvider::GenArt,
      Self::GenArtMidjourney7(_) => RouterProvider::GenArt,
      Self::GenArtMidjourney7Niji(_) => RouterProvider::GenArt,
      Self::GenArtMidjourney8(_) => RouterProvider::GenArt,

      Self::FalFlux1Dev(_) => RouterProvider::Fal,
      Self::FalFlux1Schnell(_) => RouterProvider::Fal,
      Self::FalFluxPro1p1(_) => RouterProvider::Fal,
      Self::FalFluxPro1p1Ultra(_) => RouterProvider::Fal,
      Self::FalGptImage1(_) => RouterProvider::Fal,
      Self::FalGptImage1p5(_) => RouterProvider::Fal,
      Self::FalGptImage2(_) => RouterProvider::Fal,
      Self::FalGptImage2p5Flare(_) => RouterProvider::Fal,
      Self::FalGptImage2p5Sunburst(_) => RouterProvider::Fal,
      Self::FalNanoBanana(_) => RouterProvider::Fal,
      Self::FalNanoBanana2(_) => RouterProvider::Fal,
      Self::FalNanoBananaPro(_) => RouterProvider::Fal,
      Self::FalSeedream4(_) => RouterProvider::Fal,
      Self::FalSeedream4p5(_) => RouterProvider::Fal,
      Self::FalSeedream5Lite(_) => RouterProvider::Fal,
      Self::FalQwenEdit2511Angles(_) => RouterProvider::Fal,
      Self::FalFlux2LoraAngles(_) => RouterProvider::Fal,

      Self::KinoviMidjourney7(_) => RouterProvider::KinoviWeb,
      Self::KinoviMidjourney7Niji(_) => RouterProvider::KinoviWeb,
      Self::KinoviMidjourney8(_) => RouterProvider::KinoviWeb,
      Self::KinoviSeedream5p0Pro(_) => RouterProvider::KinoviWeb,
    }
  }

  pub fn estimate_cost(&self) -> Result<ImageGenerationCostEstimate, GenArtRouterError> {
    match self {
      Self::GptImage2p6OrSeedream5p5(request) => Ok(request.estimate_cost()),
      Self::MidjourneyRequest(request) => Ok(MidjourneyCostState::from_request(request).estimate_cost()),
      // ── GenArt ──
      Self::GenArtFlux1Dev(request) => {
        Ok(GenArtFlux1DevCostState::from_request(request).estimate_cost())
      }
      Self::GenArtFlux1Schnell(request) => {
        Ok(GenArtFlux1SchnellCostState::from_request(request).estimate_cost())
      }
      Self::GenArtFluxPro1p1(request) => {
        Ok(GenArtFluxPro1p1CostState::from_request(request).estimate_cost())
      }
      Self::GenArtFluxPro1p1Ultra(request) => {
        Ok(GenArtFluxPro1p1UltraCostState::from_request(request).estimate_cost())
      }
      Self::GenArtGptImage1(request) => {
        Ok(GenArtGptImage1CostState::from_request(request).estimate_cost())
      }
      Self::GenArtGptImage1p5(request) => {
        Ok(GenArtGptImage1p5CostState::from_request(request).estimate_cost())
      }
      Self::GenArtGptImage2(request) => {
        Ok(GenArtGptImage2CostState::from_request(request).estimate_cost())
      }
      Self::GenArtGptImage2p5Flare(request) => {
        Ok(GenArtGptImage2p5FlareCostState::from_request(request).estimate_cost())
      }
      Self::GenArtGptImage2p5Sunburst(request) => {
        Ok(GenArtGptImage2p5SunburstCostState::from_request(request).estimate_cost())
      }
      Self::GenArtNanoBanana(request) => {
        Ok(GenArtNanoBananaCostState::from_request(request).estimate_cost())
      }
      Self::GenArtNanoBanana2(request) => {
        Ok(GenArtNanoBanana2CostState::from_request(request).estimate_cost())
      }
      Self::GenArtReplicateNanoBanana(request) => Ok(request.estimate_cost()),
      Self::GenArtNanoBananaPro(request) => {
        Ok(GenArtNanoBananaProCostState::from_request(request).estimate_cost())
      }
      Self::GenArtSeedream4(request) => {
        Ok(GenArtSeedream4CostState::from_request(request).estimate_cost())
      }
      Self::GenArtSeedream4p5(request) => {
        Ok(GenArtSeedream4p5CostState::from_request(request).estimate_cost())
      }
      Self::GenArtSeedream5Lite(request) => {
        Ok(GenArtSeedream5LiteCostState::from_request(request).estimate_cost())
      }
      Self::GenArtSeedream5p0Pro(request) => {
        Ok(GenArtSeedream5p0ProCostState::from_request(request).estimate_cost())
      }
      Self::GenArtSeedream5p0ProUltra(request) => {
        Ok(GenArtSeedream5p0ProUltraCostState::from_request(request).estimate_cost())
      }
      Self::GenArtQwenEdit2511Angles(request) => {
        Ok(GenArtQwenEdit2511AnglesCostState::from_request(request).estimate_cost())
      }
      Self::GenArtFlux2LoraAngles(request) => {
        Ok(GenArtFlux2LoraAnglesCostState::from_request(request).estimate_cost())
      }
      Self::GenArtMidjourney7(request) => {
        Ok(GenArtMidjourney7CostState::from_request(request).estimate_cost())
      }
      Self::GenArtMidjourney7Niji(request) => {
        Ok(GenArtMidjourney7NijiCostState::from_request(request).estimate_cost())
      }
      Self::GenArtMidjourney8(request) => {
        Ok(GenArtMidjourney8CostState::from_request(request).estimate_cost())
      }

      // ── Fal ──
      Self::FalFlux1Dev(request) => Ok(FalFlux1DevCostState::from_request(request).estimate_cost()),
      Self::FalFlux1Schnell(request) => Ok(FalFlux1SchnellCostState::from_request(request).estimate_cost()),
      Self::FalFluxPro1p1(request) => Ok(FalFluxPro1p1CostState::from_request(request).estimate_cost()),
      Self::FalFluxPro1p1Ultra(request) => Ok(FalFluxPro1p1UltraCostState::from_request(request).estimate_cost()),
      Self::FalGptImage1(request) => Ok(FalGptImage1CostState::from_request(request).estimate_cost()),
      Self::FalGptImage1p5(request) => Ok(FalGptImage1p5CostState::from_request(request).estimate_cost()),
      Self::FalGptImage2(request) => Ok(FalGptImage2CostState::from_request(request).estimate_cost()),
      Self::FalGptImage2p5Flare(request) => Ok(FalGptImage2p5FlareCostState::from_request(request).estimate_cost()),
      Self::FalGptImage2p5Sunburst(request) => Ok(FalGptImage2p5SunburstCostState::from_request(request).estimate_cost()),
      Self::FalNanoBanana(request) => Ok(FalNanoBananaCostState::from_request(request).estimate_cost()),
      Self::FalNanoBanana2(request) => Ok(FalNanoBanana2CostState::from_request(request).estimate_cost()),
      Self::FalNanoBananaPro(request) => Ok(FalNanoBananaProCostState::from_request(request).estimate_cost()),
      Self::FalSeedream4(request) => Ok(FalSeedream4CostState::from_request(request).estimate_cost()),
      Self::FalSeedream4p5(request) => Ok(FalSeedream4p5CostState::from_request(request).estimate_cost()),
      Self::FalSeedream5Lite(request) => Ok(FalSeedream5LiteCostState::from_request(request).estimate_cost()),
      Self::FalQwenEdit2511Angles(request) => Ok(FalQwenEdit2511AnglesCostState::from_request(request).estimate_cost()),
      Self::FalFlux2LoraAngles(request) => Ok(FalFlux2LoraAnglesCostState::from_request(request).estimate_cost()),

      Self::KinoviMidjourney7(request) => Ok(KinoviMidjourney7CostState::from_request(request).estimate_cost()),
      Self::KinoviMidjourney7Niji(request) => Ok(KinoviMidjourney7NijiCostState::from_request(request).estimate_cost()),
      Self::KinoviMidjourney8(request) => Ok(KinoviMidjourney8CostState::from_request(request).estimate_cost()),
      Self::KinoviSeedream5p0Pro(request) => Ok(KinoviSeedream5p0ProCostState::from_request(request).estimate_cost()),
    }
  }

  pub async fn send_request(&self, client: &RouterClient) -> Result<GenerateImageResponse, GenArtRouterError> {
    match self {
      Self::GptImage2p6OrSeedream5p5(request) => request.send(client).await,
      Self::MidjourneyRequest(request) => request.send(client.get_midjourney_client_ref()?).await,
      // ── GenArt (omni-gen image endpoint) ──
      Self::GenArtFlux1Dev(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtFlux1Schnell(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtFluxPro1p1(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtFluxPro1p1Ultra(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtGptImage1(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtGptImage1p5(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtGptImage2(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtGptImage2p5Flare(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtGptImage2p5Sunburst(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtNanoBanana(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtNanoBanana2(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtReplicateNanoBanana(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtNanoBananaPro(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtSeedream4(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtSeedream4p5(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtSeedream5Lite(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtSeedream5p0Pro(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtSeedream5p0ProUltra(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtQwenEdit2511Angles(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtFlux2LoraAngles(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtMidjourney7(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtMidjourney7Niji(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }
      Self::GenArtMidjourney8(request) => {
        let genart_client = client.get_genart_client_ref()?;
        request.send(genart_client).await
      }

      // ── Fal ──
      Self::FalFlux1Dev(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalFlux1Schnell(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalFluxPro1p1(request) => {
        // Flux Pro 1.1 is webhook-required — uses the webhook-only RouterFalClient.
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalFluxPro1p1Ultra(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalGptImage1(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalGptImage1p5(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalGptImage2(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalGptImage2p5Flare(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalGptImage2p5Sunburst(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalNanoBanana(request) => {
        // nano_banana (Gemini 2.5 Flash) is webhook-required.
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalNanoBanana2(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalNanoBananaPro(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalSeedream4(request) => {
        // Seedream v4 is webhook-required.
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalSeedream4p5(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalSeedream5Lite(request) => {
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalQwenEdit2511Angles(request) => {
        // Webhook-required endpoint.
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }
      Self::FalFlux2LoraAngles(request) => {
        // Webhook-required endpoint.
        let fal_client = client.get_fal_client_ref()?;
        request.send(fal_client).await
      }

      // ── Kinovi / KinoviWeb (Midjourney + Seedream) ──
      Self::KinoviMidjourney7(request) => {
        let seedance_client = client.get_kinovi_web_client_ref()
          .map_err(GenArtRouterError::Client)?;
        request.send(seedance_client).await
      }
      Self::KinoviMidjourney7Niji(request) => {
        let seedance_client = client.get_kinovi_web_client_ref()
          .map_err(GenArtRouterError::Client)?;
        request.send(seedance_client).await
      }
      Self::KinoviMidjourney8(request) => {
        let seedance_client = client.get_kinovi_web_client_ref()
          .map_err(GenArtRouterError::Client)?;
        request.send(seedance_client).await
      }
      Self::KinoviSeedream5p0Pro(request) => {
        let seedance_client = client.get_kinovi_web_client_ref()
          .map_err(GenArtRouterError::Client)?;
        request.send(seedance_client).await
      }
    }
  }
}
