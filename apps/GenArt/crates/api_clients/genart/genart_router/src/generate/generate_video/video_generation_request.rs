use crate::generate::generate_video::providers::kling_4p0::Kling4p0Request;
use crate::generate::generate_video::providers::happy_wan_1p0::HappyWan1p0Request;
use crate::api::router_provider::RouterProvider;
use crate::client::router_client::RouterClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_video::generate_video_response::GenerateVideoResponse;
use crate::generate::generate_video::video_generation_cost_estimate::VideoGenerationCostEstimate;
use crate::generate::generate_video::providers::genart::grok_imagine_video::cost::GenArtGrokImagineVideoCostState;
use crate::generate::generate_video::providers::genart::grok_imagine_video::request::GenArtGrokImagineVideoRequestState;
use crate::generate::generate_video::providers::genart::grok_imagine_video_1p5::cost::GenArtGrokImagineVideo1p5CostState;
use crate::generate::generate_video::providers::genart::grok_imagine_video_1p5::request::GenArtGrokImagineVideo1p5RequestState;
use crate::generate::generate_video::providers::genart::happy_horse_1p0::cost::GenArtHappyHorse1p0CostState;
use crate::generate::generate_video::providers::genart::happy_horse_1p0::request::GenArtHappyHorse1p0RequestState;
use crate::generate::generate_video::providers::genart::kling_1_6_pro::cost::GenArtKling16ProCostState;
use crate::generate::generate_video::providers::genart::kling_1_6_pro::request::GenArtKling16ProRequestState;
use crate::generate::generate_video::providers::genart::kling_2_1_master::cost::GenArtKling21MasterCostState;
use crate::generate::generate_video::providers::genart::kling_2_1_master::request::GenArtKling21MasterRequestState;
use crate::generate::generate_video::providers::genart::kling_2_1_pro::cost::GenArtKling21ProCostState;
use crate::generate::generate_video::providers::genart::kling_2_1_pro::request::GenArtKling21ProRequestState;
use crate::generate::generate_video::providers::genart::kling_2_5_turbo_pro::cost::GenArtKling2p5TurboProCostState;
use crate::generate::generate_video::providers::genart::kling_2_5_turbo_pro::request::GenArtKling2p5TurboProRequestState;
use crate::generate::generate_video::providers::genart::kling_2_6_pro::cost::GenArtKling2p6ProCostState;
use crate::generate::generate_video::providers::genart::kling_2_6_pro::request::GenArtKling2p6ProRequestState;
use crate::generate::generate_video::providers::genart::kling_3p0_pro::cost::GenArtKling3p0ProCostState;
use crate::generate::generate_video::providers::genart::kling_3p0_pro::request::GenArtKling3p0ProRequestState;
use crate::generate::generate_video::providers::genart::flux_3::cost::GenArtFlux3CostState;
use crate::generate::generate_video::providers::genart::flux_3::request::GenArtFlux3RequestState;
use crate::generate::generate_video::providers::genart::flux_3_draft::cost::GenArtFlux3DraftCostState;
use crate::generate::generate_video::providers::genart::flux_3_draft::request::GenArtFlux3DraftRequestState;
use crate::generate::generate_video::providers::genart::kling_3p0_standard::cost::GenArtKling3p0StandardCostState;
use crate::generate::generate_video::providers::genart::kling_3p0_standard::request::GenArtKling3p0StandardRequestState;
use crate::generate::generate_video::providers::genart::minimax_h3::cost::GenArtMinimaxH3CostState;
use crate::generate::generate_video::providers::genart::minimax_h3::request::GenArtMinimaxH3RequestState;
use crate::generate::generate_video::providers::genart::preview_model::cost::GenArtPreviewModelCostState;
use crate::generate::generate_video::providers::genart::preview_model::request::GenArtPreviewModelRequestState;
use crate::generate::generate_video::providers::genart::preview_model_fast::cost::GenArtPreviewModelFastCostState;
use crate::generate::generate_video::providers::genart::preview_model_fast::request::GenArtPreviewModelFastRequestState;
use crate::generate::generate_video::providers::genart::seedance_1p0_lite::cost::GenArtSeedance10LiteCostState;
use crate::generate::generate_video::providers::genart::seedance_1p0_lite::request::GenArtSeedance10LiteRequestState;
use crate::generate::generate_video::providers::genart::seedance_1p5_pro::cost::GenArtSeedance1p5ProCostState;
use crate::generate::generate_video::providers::genart::seedance_1p5_pro::request::GenArtSeedance1p5ProRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0::cost::GenArtSeedance2p0CostState;
use crate::generate::generate_video::providers::genart::seedance_2p0::request::GenArtSeedance2p0RequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_fast::cost::GenArtSeedance2p0FastCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_fast::request::GenArtSeedance2p0FastRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bp::cost::GenArtSeedance2p0BytePlusCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bp::request::GenArtSeedance2p0BytePlusRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bp_fast::cost::GenArtSeedance2p0BytePlusFastCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bp_fast::request::GenArtSeedance2p0BytePlusFastRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bpu::cost::GenArtSeedance2p0BytePlusUltraCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bpu::request::GenArtSeedance2p0BytePlusUltraRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bpu_fast::cost::GenArtSeedance2p0BytePlusUltraFastCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bpu_fast::request::GenArtSeedance2p0BytePlusUltraFastRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_mini::cost::GenArtSeedance2p0MiniCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_mini::request::GenArtSeedance2p0MiniRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p5::cost::GenArtSeedance2p5CostState;
use crate::generate::generate_video::providers::genart::seedance_2p5::request::GenArtSeedance2p5RequestState;
use crate::generate::generate_video::providers::genart::seedance_2p5_u::cost::GenArtSeedance2p5UltraCostState;
use crate::generate::generate_video::providers::genart::seedance_2p5_u::request::GenArtSeedance2p5UltraRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p5_preview::cost::GenArtSeedance2p5PreviewCostState;
use crate::generate::generate_video::providers::genart::seedance_2p5_preview::request::GenArtSeedance2p5PreviewRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bp_mini::cost::GenArtSeedance2p0BytePlusMiniCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bp_mini::request::GenArtSeedance2p0BytePlusMiniRequestState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bpu_mini::cost::GenArtSeedance2p0BytePlusUltraMiniCostState;
use crate::generate::generate_video::providers::genart::seedance_2p0_bpu_mini::request::GenArtSeedance2p0BytePlusUltraMiniRequestState;
use crate::generate::generate_video::providers::genart::sora_2::cost::GenArtSora2CostState;
use crate::generate::generate_video::providers::genart::sora_2::request::GenArtSora2RequestState;
use crate::generate::generate_video::providers::genart::sora_2_pro::cost::GenArtSora2ProCostState;
use crate::generate::generate_video::providers::genart::sora_2_pro::request::GenArtSora2ProRequestState;
use crate::generate::generate_video::providers::genart::veo_2::cost::GenArtVeo2CostState;
use crate::generate::generate_video::providers::genart::veo_2::request::GenArtVeo2RequestState;
use crate::generate::generate_video::providers::genart::veo_3::cost::GenArtVeo3CostState;
use crate::generate::generate_video::providers::genart::veo_3::request::GenArtVeo3RequestState;
use crate::generate::generate_video::providers::genart::veo_3_fast::cost::GenArtVeo3FastCostState;
use crate::generate::generate_video::providers::genart::veo_3_fast::request::GenArtVeo3FastRequestState;
use crate::generate::generate_video::providers::genart::veo_3p1::cost::GenArtVeo3p1CostState;
use crate::generate::generate_video::providers::genart::veo_3p1::request::GenArtVeo3p1RequestState;
use crate::generate::generate_video::providers::genart::veo_3p1_fast::cost::GenArtVeo3p1FastCostState;
use crate::generate::generate_video::providers::genart::veo_3p1_fast::request::GenArtVeo3p1FastRequestState;
use crate::generate::generate_video::providers::genart::veo_3p1_lite::cost::GenArtVeo3p1LiteCostState;
use crate::generate::generate_video::providers::genart::veo_3p1_lite::request::GenArtVeo3p1LiteRequestState;
use crate::generate::generate_video::providers::genart::vidu_q3::cost::GenArtViduQ3CostState;
use crate::generate::generate_video::providers::genart::vidu_q3::request::GenArtViduQ3RequestState;
use crate::generate::generate_video::providers::genart::vidu_q3_turbo::cost::GenArtViduQ3TurboCostState;
use crate::generate::generate_video::providers::genart::vidu_q3_turbo::request::GenArtViduQ3TurboRequestState;
use crate::generate::generate_video::providers::fal::kling_1_6_pro::cost::FalKling16ProCostState;
use crate::generate::generate_video::providers::fal::kling_1_6_pro::request::FalKling16ProRequestState;
use crate::generate::generate_video::providers::fal::kling_2_1_master::cost::FalKling21MasterCostState;
use crate::generate::generate_video::providers::fal::kling_2_1_master::request::FalKling21MasterRequestState;
use crate::generate::generate_video::providers::fal::kling_2_1_pro::cost::FalKling21ProCostState;
use crate::generate::generate_video::providers::fal::kling_2_1_pro::request::FalKling21ProRequestState;
use crate::generate::generate_video::providers::fal::kling_2_5_turbo_pro::cost::FalKling2p5TurboProCostState;
use crate::generate::generate_video::providers::fal::kling_2_5_turbo_pro::request::FalKling2p5TurboProRequestState;
use crate::generate::generate_video::providers::fal::kling_2_6_pro::cost::FalKling2p6ProCostState;
use crate::generate::generate_video::providers::fal::kling_2_6_pro::request::FalKling2p6ProRequestState;
use crate::generate::generate_video::providers::fal::kling_3p0_pro::cost::FalKling3p0ProCostState;
use crate::generate::generate_video::providers::fal::kling_3p0_pro::request::FalKling3p0ProRequestState;
use crate::generate::generate_video::providers::fal::flux_3::cost::FalFlux3CostState;
use crate::generate::generate_video::providers::fal::flux_3::request::FalFlux3RequestState;
use crate::generate::generate_video::providers::fal::flux_3_draft::cost::FalFlux3DraftCostState;
use crate::generate::generate_video::providers::fal::flux_3_draft::request::FalFlux3DraftRequestState;
use crate::generate::generate_video::providers::fal::kling_3p0_standard::cost::FalKling3p0StandardCostState;
use crate::generate::generate_video::providers::fal::kling_3p0_standard::request::FalKling3p0StandardRequestState;
use crate::generate::generate_video::providers::fal::minimax_h3::cost::FalMinimaxH3CostState;
use crate::generate::generate_video::providers::fal::minimax_h3::request::FalMinimaxH3RequestState;
use crate::generate::generate_video::providers::fal::seedance_1p0_lite::cost::FalSeedance10LiteCostState;
use crate::generate::generate_video::providers::fal::seedance_1p0_lite::request::FalSeedance10LiteRequestState;
use crate::generate::generate_video::providers::fal::sora_2::cost::FalSora2CostState;
use crate::generate::generate_video::providers::fal::sora_2::request::FalSora2RequestState;
use crate::generate::generate_video::providers::fal::sora_2_pro::cost::FalSora2ProCostState;
use crate::generate::generate_video::providers::fal::sora_2_pro::request::FalSora2ProRequestState;
use crate::generate::generate_video::providers::fal::seedance_1p5_pro::cost::FalSeedance1p5ProCostState;
use crate::generate::generate_video::providers::fal::seedance_1p5_pro::request::FalSeedance1p5ProRequestState;
use crate::generate::generate_video::providers::fal::veo_2::cost::FalVeo2CostState;
use crate::generate::generate_video::providers::fal::veo_2::request::FalVeo2RequestState;
use crate::generate::generate_video::providers::fal::veo_3::cost::FalVeo3CostState;
use crate::generate::generate_video::providers::fal::veo_3::request::FalVeo3RequestState;
use crate::generate::generate_video::providers::fal::veo_3_fast::cost::FalVeo3FastCostState;
use crate::generate::generate_video::providers::fal::veo_3_fast::request::FalVeo3FastRequestState;
use crate::generate::generate_video::providers::fal::veo_3p1::cost::FalVeo3p1CostState;
use crate::generate::generate_video::providers::fal::veo_3p1::request::FalVeo3p1RequestState;
use crate::generate::generate_video::providers::fal::veo_3p1_fast::cost::FalVeo3p1FastCostState;
use crate::generate::generate_video::providers::fal::veo_3p1_fast::request::FalVeo3p1FastRequestState;
use crate::generate::generate_video::providers::fal::veo_3p1_lite::cost::FalVeo3p1LiteCostState;
use crate::generate::generate_video::providers::fal::veo_3p1_lite::request::FalVeo3p1LiteRequestState;
use crate::generate::generate_video::providers::fal::vidu_q3::cost::FalViduQ3CostState;
use crate::generate::generate_video::providers::fal::vidu_q3::request::FalViduQ3RequestState;
use crate::generate::generate_video::providers::fal::vidu_q3_turbo::cost::FalViduQ3TurboCostState;
use crate::generate::generate_video::providers::fal::vidu_q3_turbo::request::FalViduQ3TurboRequestState;
use crate::generate::generate_video::providers::grok_api::grok_imagine_video::cost::GrokApiGrokImagineVideoCostState;
use crate::generate::generate_video::providers::grok_api::grok_imagine_video::request::GrokApiGrokImagineVideoRequestState;
use crate::generate::generate_video::providers::grok_api::grok_imagine_video_1p5::cost::GrokApiGrokImagineVideo1p5CostState;
use crate::generate::generate_video::providers::grok_api::grok_imagine_video_1p5::request::GrokApiGrokImagineVideo1p5RequestState;
use crate::generate::generate_video::providers::kinovi::happy_horse_1p0::cost::KinoviHappyHorse1p0CostState;
use crate::generate::generate_video::providers::kinovi::happy_horse_1p0::request::KinoviHappyHorse1p0RequestState;
use crate::generate::generate_video::providers::kinovi::seedance_2p0::cost::KinoviSeedance2p0CostState;
use crate::generate::generate_video::providers::kinovi::seedance_2p0::request::KinoviSeedance2p0RequestState;
use crate::generate::generate_video::providers::kinovi::seedance_2p0_fast::cost::KinoviSeedance2p0FastCostState;
use crate::generate::generate_video::providers::kinovi::seedance_2p0_fast::request::KinoviSeedance2p0FastRequestState;
use crate::generate::generate_video::providers::kinovi::seedance_2p0_mini::cost::KinoviSeedance2p0MiniCostState;
use crate::generate::generate_video::providers::kinovi::seedance_2p0_mini::request::KinoviSeedance2p0MiniRequestState;
use crate::generate::generate_video::providers::kinovi::seedance_2p5::cost::KinoviSeedance2p5CostState;
use crate::generate::generate_video::providers::kinovi::seedance_2p5::request::KinoviSeedance2p5RequestState;
use crate::generate::generate_video::providers::kinovi::seedance_2p5_preview::cost::KinoviSeedance2p5PreviewCostState;
use crate::generate::generate_video::providers::kinovi::seedance_2p5_preview::request::KinoviSeedance2p5PreviewRequestState;

#[derive(Clone, Debug)]
pub enum VideoGenerationRequest {
  Kling4p0(Kling4p0Request),
  GenArtGrokImagineVideo(GenArtGrokImagineVideoRequestState),
  GenArtGrokImagineVideo1p5(GenArtGrokImagineVideo1p5RequestState),
  GenArtFlux3(GenArtFlux3RequestState),
  GenArtFlux3Draft(GenArtFlux3DraftRequestState),
  GenArtHappyHorse1p0(GenArtHappyHorse1p0RequestState),
  GenArtHappyWan1p0(HappyWan1p0Request),
  GenArtKling16Pro(GenArtKling16ProRequestState),
  GenArtKling21Master(GenArtKling21MasterRequestState),
  GenArtKling21Pro(GenArtKling21ProRequestState),
  GenArtKling2p5TurboPro(GenArtKling2p5TurboProRequestState),
  GenArtKling2p6Pro(GenArtKling2p6ProRequestState),
  GenArtKling3p0Pro(GenArtKling3p0ProRequestState),
  GenArtKling3p0Standard(GenArtKling3p0StandardRequestState),
  GenArtMinimaxH3(GenArtMinimaxH3RequestState),
  GenArtPreviewModel(GenArtPreviewModelRequestState),
  GenArtPreviewModelFast(GenArtPreviewModelFastRequestState),
  GenArtSeedance10Lite(GenArtSeedance10LiteRequestState),
  GenArtSeedance1p5Pro(GenArtSeedance1p5ProRequestState),
  GenArtSeedance2p0(GenArtSeedance2p0RequestState),
  GenArtSeedance2p0Fast(GenArtSeedance2p0FastRequestState),
  GenArtSeedance2p0BytePlus(GenArtSeedance2p0BytePlusRequestState),
  GenArtSeedance2p0BytePlusFast(GenArtSeedance2p0BytePlusFastRequestState),
  GenArtSeedance2p0BytePlusUltra(GenArtSeedance2p0BytePlusUltraRequestState),
  GenArtSeedance2p0BytePlusUltraFast(GenArtSeedance2p0BytePlusUltraFastRequestState),
  GenArtSeedance2p0Mini(GenArtSeedance2p0MiniRequestState),
  GenArtSeedance2p5Preview(GenArtSeedance2p5PreviewRequestState),
  GenArtSeedance2p5(GenArtSeedance2p5RequestState),
  GenArtSeedance2p5Ultra(GenArtSeedance2p5UltraRequestState),
  GenArtSeedance2p0BytePlusMini(GenArtSeedance2p0BytePlusMiniRequestState),
  GenArtSeedance2p0BytePlusUltraMini(GenArtSeedance2p0BytePlusUltraMiniRequestState),
  GenArtSora2(GenArtSora2RequestState),
  GenArtSora2Pro(GenArtSora2ProRequestState),
  GenArtVeo2(GenArtVeo2RequestState),
  GenArtVeo3(GenArtVeo3RequestState),
  GenArtVeo3Fast(GenArtVeo3FastRequestState),
  GenArtVeo3p1(GenArtVeo3p1RequestState),
  GenArtVeo3p1Fast(GenArtVeo3p1FastRequestState),
  GenArtVeo3p1Lite(GenArtVeo3p1LiteRequestState),
  GenArtViduQ3(GenArtViduQ3RequestState),
  GenArtViduQ3Turbo(GenArtViduQ3TurboRequestState),
  FalFlux3(FalFlux3RequestState),
  FalFlux3Draft(FalFlux3DraftRequestState),
  FalKling16Pro(FalKling16ProRequestState),
  FalKling21Master(FalKling21MasterRequestState),
  FalKling21Pro(FalKling21ProRequestState),
  FalKling2p5TurboPro(FalKling2p5TurboProRequestState),
  FalKling2p6Pro(FalKling2p6ProRequestState),
  FalKling3p0Pro(FalKling3p0ProRequestState),
  FalKling3p0Standard(FalKling3p0StandardRequestState),
  FalMinimaxH3(FalMinimaxH3RequestState),
  FalSeedance10Lite(FalSeedance10LiteRequestState),
  FalSeedance1p5Pro(FalSeedance1p5ProRequestState),
  FalSora2(FalSora2RequestState),
  FalSora2Pro(FalSora2ProRequestState),
  FalVeo2(FalVeo2RequestState),
  FalVeo3(FalVeo3RequestState),
  FalVeo3Fast(FalVeo3FastRequestState),
  FalVeo3p1(FalVeo3p1RequestState),
  FalVeo3p1Fast(FalVeo3p1FastRequestState),
  FalVeo3p1Lite(FalVeo3p1LiteRequestState),
  FalViduQ3(FalViduQ3RequestState),
  FalViduQ3Turbo(FalViduQ3TurboRequestState),
  GrokApiGrokImagineVideo(GrokApiGrokImagineVideoRequestState),
  GrokApiGrokImagineVideo1p5(GrokApiGrokImagineVideo1p5RequestState),
  KinoviHappyHorse1p0(KinoviHappyHorse1p0RequestState),
  KinoviSeedance2p0(KinoviSeedance2p0RequestState),
  KinoviSeedance2p0Fast(KinoviSeedance2p0FastRequestState),
  KinoviSeedance2p0Mini(KinoviSeedance2p0MiniRequestState),
  KinoviSeedance2p5Preview(KinoviSeedance2p5PreviewRequestState),
  KinoviSeedance2p5(KinoviSeedance2p5RequestState),
}

impl VideoGenerationRequest {

  pub fn get_provider(&self) -> RouterProvider {
    match self {
      Self::Kling4p0(request) => request.provider(),
      Self::GenArtGrokImagineVideo(_) => RouterProvider::GenArt,
      Self::GenArtGrokImagineVideo1p5(_) => RouterProvider::GenArt,
      Self::GenArtHappyHorse1p0(_) => RouterProvider::GenArt,
      Self::GenArtHappyWan1p0(_) => RouterProvider::GenArt,
      Self::GenArtKling16Pro(_) => RouterProvider::GenArt,
      Self::GenArtKling21Master(_) => RouterProvider::GenArt,
      Self::GenArtKling21Pro(_) => RouterProvider::GenArt,
      Self::GenArtKling2p5TurboPro(_) => RouterProvider::GenArt,
      Self::GenArtKling2p6Pro(_) => RouterProvider::GenArt,
      Self::GenArtKling3p0Pro(_) => RouterProvider::GenArt,
      Self::GenArtFlux3(_) => RouterProvider::GenArt,
      Self::GenArtFlux3Draft(_) => RouterProvider::GenArt,
      Self::GenArtKling3p0Standard(_) => RouterProvider::GenArt,
      Self::GenArtMinimaxH3(_) => RouterProvider::GenArt,
      Self::GenArtPreviewModel(_) => RouterProvider::GenArt,
      Self::GenArtPreviewModelFast(_) => RouterProvider::GenArt,
      Self::GenArtSeedance10Lite(_) => RouterProvider::GenArt,
      Self::GenArtSeedance1p5Pro(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0Fast(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0BytePlus(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0BytePlusFast(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0BytePlusUltra(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0BytePlusUltraFast(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0Mini(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p5Preview(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p5(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p5Ultra(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0BytePlusMini(_) => RouterProvider::GenArt,
      Self::GenArtSeedance2p0BytePlusUltraMini(_) => RouterProvider::GenArt,
      Self::GenArtSora2(_) => RouterProvider::GenArt,
      Self::GenArtSora2Pro(_) => RouterProvider::GenArt,
      Self::GenArtVeo2(_) => RouterProvider::GenArt,
      Self::GenArtVeo3(_) => RouterProvider::GenArt,
      Self::GenArtVeo3Fast(_) => RouterProvider::GenArt,
      Self::GenArtVeo3p1(_) => RouterProvider::GenArt,
      Self::GenArtVeo3p1Fast(_) => RouterProvider::GenArt,
      Self::GenArtVeo3p1Lite(_) => RouterProvider::GenArt,
      Self::GenArtViduQ3(_) => RouterProvider::GenArt,
      Self::GenArtViduQ3Turbo(_) => RouterProvider::GenArt,
      Self::FalKling16Pro(_) => RouterProvider::Fal,
      Self::FalKling21Master(_) => RouterProvider::Fal,
      Self::FalKling21Pro(_) => RouterProvider::Fal,
      Self::FalKling2p5TurboPro(_) => RouterProvider::Fal,
      Self::FalKling2p6Pro(_) => RouterProvider::Fal,
      Self::FalKling3p0Pro(_) => RouterProvider::Fal,
      Self::FalFlux3(_) => RouterProvider::Fal,
      Self::FalFlux3Draft(_) => RouterProvider::Fal,
      Self::FalKling3p0Standard(_) => RouterProvider::Fal,
      Self::FalMinimaxH3(_) => RouterProvider::Fal,
      Self::FalSeedance10Lite(_) => RouterProvider::Fal,
      Self::FalSeedance1p5Pro(_) => RouterProvider::Fal,
      Self::FalSora2(_) => RouterProvider::Fal,
      Self::FalSora2Pro(_) => RouterProvider::Fal,
      Self::FalVeo2(_) => RouterProvider::Fal,
      Self::FalVeo3(_) => RouterProvider::Fal,
      Self::FalVeo3Fast(_) => RouterProvider::Fal,
      Self::FalVeo3p1(_) => RouterProvider::Fal,
      Self::FalVeo3p1Fast(_) => RouterProvider::Fal,
      Self::FalVeo3p1Lite(_) => RouterProvider::Fal,
      Self::FalViduQ3(_) => RouterProvider::Fal,
      Self::FalViduQ3Turbo(_) => RouterProvider::Fal,
      Self::GrokApiGrokImagineVideo(_) => RouterProvider::GrokApi,
      Self::GrokApiGrokImagineVideo1p5(_) => RouterProvider::GrokApi,
      Self::KinoviHappyHorse1p0(_) => RouterProvider::KinoviWeb,
      Self::KinoviSeedance2p0(_) => RouterProvider::KinoviWeb,
      Self::KinoviSeedance2p0Fast(_) => RouterProvider::KinoviWeb,
      Self::KinoviSeedance2p0Mini(_) => RouterProvider::KinoviWeb,
      Self::KinoviSeedance2p5Preview(_) => RouterProvider::KinoviWeb,
      Self::KinoviSeedance2p5(_) => RouterProvider::KinoviWeb,
    }
  }

  /// Return a cost estimate to fulfill the request.
  pub fn estimate_cost(&self) -> Result<VideoGenerationCostEstimate, GenArtRouterError> {
    match self {
      Self::Kling4p0(request) => Ok(request.estimate_cost()),
      Self::GenArtHappyWan1p0(request) => Ok(request.estimate_cost()),
      VideoGenerationRequest::GenArtGrokImagineVideo(request) => Ok(GenArtGrokImagineVideoCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtGrokImagineVideo1p5(request) => GenArtGrokImagineVideo1p5CostState::from_request(request).estimate_cost(),
      VideoGenerationRequest::GenArtHappyHorse1p0(request) => Ok(GenArtHappyHorse1p0CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtKling16Pro(request) => Ok(GenArtKling16ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtKling21Master(request) => Ok(GenArtKling21MasterCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtKling21Pro(request) => Ok(GenArtKling21ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtKling2p5TurboPro(request) => Ok(GenArtKling2p5TurboProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtKling2p6Pro(request) => Ok(GenArtKling2p6ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtKling3p0Pro(request) => Ok(GenArtKling3p0ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtFlux3(request) => Ok(GenArtFlux3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtFlux3Draft(request) => Ok(GenArtFlux3DraftCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtKling3p0Standard(request) => Ok(GenArtKling3p0StandardCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtMinimaxH3(request) => Ok(GenArtMinimaxH3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtPreviewModel(request) => Ok(GenArtPreviewModelCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtPreviewModelFast(request) => Ok(GenArtPreviewModelFastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance10Lite(request) => Ok(GenArtSeedance10LiteCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance1p5Pro(request) => Ok(GenArtSeedance1p5ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0(request) => Ok(GenArtSeedance2p0CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0Fast(request) => Ok(GenArtSeedance2p0FastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0BytePlus(request) => Ok(GenArtSeedance2p0BytePlusCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0BytePlusFast(request) => Ok(GenArtSeedance2p0BytePlusFastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0BytePlusUltra(request) => Ok(GenArtSeedance2p0BytePlusUltraCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0BytePlusUltraFast(request) => Ok(GenArtSeedance2p0BytePlusUltraFastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0Mini(request) => Ok(GenArtSeedance2p0MiniCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p5Preview(request) => Ok(GenArtSeedance2p5PreviewCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p5(request) => Ok(GenArtSeedance2p5CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p5Ultra(request) => Ok(GenArtSeedance2p5UltraCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0BytePlusMini(request) => Ok(GenArtSeedance2p0BytePlusMiniCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSeedance2p0BytePlusUltraMini(request) => Ok(GenArtSeedance2p0BytePlusUltraMiniCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSora2(request) => Ok(GenArtSora2CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtSora2Pro(request) => Ok(GenArtSora2ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtVeo2(request) => Ok(GenArtVeo2CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtVeo3(request) => Ok(GenArtVeo3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtVeo3Fast(request) => Ok(GenArtVeo3FastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtVeo3p1(request) => Ok(GenArtVeo3p1CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtVeo3p1Fast(request) => Ok(GenArtVeo3p1FastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtVeo3p1Lite(request) => Ok(GenArtVeo3p1LiteCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtViduQ3(request) => Ok(GenArtViduQ3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GenArtViduQ3Turbo(request) => Ok(GenArtViduQ3TurboCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalKling16Pro(request) => Ok(FalKling16ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalKling21Master(request) => Ok(FalKling21MasterCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalKling21Pro(request) => Ok(FalKling21ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalKling2p5TurboPro(request) => Ok(FalKling2p5TurboProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalKling2p6Pro(request) => Ok(FalKling2p6ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalKling3p0Pro(request) => Ok(FalKling3p0ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalFlux3(request) => Ok(FalFlux3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalFlux3Draft(request) => Ok(FalFlux3DraftCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalKling3p0Standard(request) => Ok(FalKling3p0StandardCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalMinimaxH3(request) => Ok(FalMinimaxH3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalSeedance10Lite(request) => Ok(FalSeedance10LiteCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalSeedance1p5Pro(request) => Ok(FalSeedance1p5ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalSora2(request) => Ok(FalSora2CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalSora2Pro(request) => Ok(FalSora2ProCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalVeo2(request) => Ok(FalVeo2CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalVeo3(request) => Ok(FalVeo3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalVeo3Fast(request) => Ok(FalVeo3FastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalVeo3p1(request) => Ok(FalVeo3p1CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalVeo3p1Fast(request) => Ok(FalVeo3p1FastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalVeo3p1Lite(request) => Ok(FalVeo3p1LiteCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalViduQ3(request) => Ok(FalViduQ3CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::FalViduQ3Turbo(request) => Ok(FalViduQ3TurboCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GrokApiGrokImagineVideo(request) => Ok(GrokApiGrokImagineVideoCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::GrokApiGrokImagineVideo1p5(request) => GrokApiGrokImagineVideo1p5CostState::from_request(request).estimate_cost(),
      VideoGenerationRequest::KinoviHappyHorse1p0(request) => Ok(KinoviHappyHorse1p0CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::KinoviSeedance2p0(request) => Ok(KinoviSeedance2p0CostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::KinoviSeedance2p0Fast(request) => Ok(KinoviSeedance2p0FastCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::KinoviSeedance2p0Mini(request) => Ok(KinoviSeedance2p0MiniCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::KinoviSeedance2p5Preview(request) => Ok(KinoviSeedance2p5PreviewCostState::from_request(request).estimate_cost()),
      VideoGenerationRequest::KinoviSeedance2p5(request) => Ok(KinoviSeedance2p5CostState::from_request(request).estimate_cost()),
    }
  }

  /// Send the video generation request
  /// If successful, returns the job IDs.
  pub async fn send_request(&self, client: &RouterClient) -> Result<GenerateVideoResponse, GenArtRouterError> {
    match self {
      Self::Kling4p0(request) => request.send(client).await,
      Self::GenArtHappyWan1p0(request) => request.send(client.get_genart_client_ref()?).await,
      VideoGenerationRequest::GenArtGrokImagineVideo(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtGrokImagineVideo1p5(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtHappyHorse1p0(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtKling16Pro(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtKling21Master(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtKling21Pro(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtKling2p5TurboPro(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtKling2p6Pro(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtKling3p0Pro(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtKling3p0Standard(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtMinimaxH3(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtFlux3(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtFlux3Draft(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtPreviewModel(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtPreviewModelFast(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance10Lite(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance1p5Pro(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0Fast(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0BytePlus(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0BytePlusFast(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0BytePlusUltra(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0BytePlusUltraFast(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0Mini(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p5Preview(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p5(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p5Ultra(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0BytePlusMini(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSeedance2p0BytePlusUltraMini(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSora2(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtSora2Pro(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtVeo2(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtVeo3(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtVeo3Fast(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtVeo3p1(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtVeo3p1Fast(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtVeo3p1Lite(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtViduQ3(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GenArtViduQ3Turbo(request) => {
        let client_ref = client.get_genart_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalKling16Pro(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalKling21Master(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalKling21Pro(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalKling2p5TurboPro(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalKling2p6Pro(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalKling3p0Pro(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalKling3p0Standard(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalMinimaxH3(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalFlux3(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalFlux3Draft(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalSeedance10Lite(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalSeedance1p5Pro(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalSora2(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalSora2Pro(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalVeo2(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalVeo3(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalVeo3Fast(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalVeo3p1(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalVeo3p1Fast(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalVeo3p1Lite(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalViduQ3(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::FalViduQ3Turbo(request) => {
        let client_ref = client.get_fal_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GrokApiGrokImagineVideo(request) => {
        let client_ref = client.get_grok_api_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::GrokApiGrokImagineVideo1p5(request) => {
        let client_ref = client.get_grok_api_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::KinoviHappyHorse1p0(request) => {
        let client_ref = client.get_kinovi_web_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::KinoviSeedance2p0(request) => {
        let client_ref = client.get_kinovi_web_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::KinoviSeedance2p0Fast(request) => {
        let client_ref = client.get_kinovi_web_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::KinoviSeedance2p0Mini(request) => {
        let client_ref = client.get_kinovi_web_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::KinoviSeedance2p5Preview(request) => {
        let client_ref = client.get_kinovi_web_client_ref()?;
        request.send(client_ref).await
      },
      VideoGenerationRequest::KinoviSeedance2p5(request) => {
        let client_ref = client.get_kinovi_web_client_ref()?;
        request.send(client_ref).await
      },
    }
  }
}
