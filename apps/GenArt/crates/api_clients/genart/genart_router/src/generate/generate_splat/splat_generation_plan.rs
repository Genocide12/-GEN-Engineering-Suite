use crate::client::router_client::RouterClient;
use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_splat::cost::genart::estimate_splat_cost_genart_marble_0p1_mini::estimate_splat_cost_genart_marble_0p1_mini;
use crate::generate::generate_splat::cost::genart::estimate_splat_cost_genart_marble_0p1_plus::estimate_splat_cost_genart_marble_0p1_plus;
use crate::generate::generate_splat::execute::genart::generate_splat_genart_marble_0p1_mini::execute_genart_marble_0p1_mini;
use crate::generate::generate_splat::execute::genart::generate_splat_genart_marble_0p1_plus::execute_genart_marble_0p1_plus;
use crate::generate::generate_splat::generate_splat_response::GenerateSplatResponse;
use crate::generate::generate_splat::plan::genart::plan_generate_splat_genart_marble_0p1_mini::PlanGenArtMarble0p1Mini;
use crate::generate::generate_splat::plan::genart::plan_generate_splat_genart_marble_0p1_plus::PlanGenArtMarble0p1Plus;
use crate::generate::generate_splat::splat_generation_cost_estimate::SplatGenerationCostEstimate;

#[derive(Debug)]
pub enum SplatGenerationPlan {
  GenArtMarble0p1Mini(PlanGenArtMarble0p1Mini),
  GenArtMarble0p1Plus(PlanGenArtMarble0p1Plus),
}

impl SplatGenerationPlan {
  pub async fn generate_splat(
    &self,
    client: &RouterClient,
  ) -> Result<GenerateSplatResponse, GenArtRouterError> {
    match self {
      SplatGenerationPlan::GenArtMarble0p1Mini(plan) => {
        let genart_client = client.get_genart_client_ref()?;
        execute_genart_marble_0p1_mini(plan, genart_client).await
      }
      SplatGenerationPlan::GenArtMarble0p1Plus(plan) => {
        let genart_client = client.get_genart_client_ref()?;
        execute_genart_marble_0p1_plus(plan, genart_client).await
      }
    }
  }

  pub fn estimate_costs(&self) -> SplatGenerationCostEstimate {
    match self {
      SplatGenerationPlan::GenArtMarble0p1Mini(plan) => {
        estimate_splat_cost_genart_marble_0p1_mini(plan)
      }
      SplatGenerationPlan::GenArtMarble0p1Plus(plan) => {
        estimate_splat_cost_genart_marble_0p1_plus(plan)
      }
    }
  }
}
