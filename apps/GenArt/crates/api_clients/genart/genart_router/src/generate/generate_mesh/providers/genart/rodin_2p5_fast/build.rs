use enums::common::generation::common_mesh_model::CommonMeshModel as CommonMeshModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_mesh::generate_mesh_request_builder::GenerateMeshRequestBuilder;
use crate::generate::generate_mesh::mesh_generation_draft_or_request::MeshGenerationDraftOrRequest;
use crate::generate::generate_mesh::mesh_generation_request::MeshGenerationRequest;
use crate::generate::generate_mesh::providers::genart::build_common::build_genart_omni_mesh_request;
use crate::generate::generate_mesh::providers::genart::rodin_2p5_fast::request::GenArtRodin2p5FastRequestState;

pub fn build_genart_rodin_2p5_fast(builder: GenerateMeshRequestBuilder) -> Result<MeshGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_mesh_request(builder, CommonMeshModelEnum::Rodin2p5Fast)?;
  let state = GenArtRodin2p5FastRequestState { request };
  Ok(MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::GenArtRodin2p5Fast(state)))
}
