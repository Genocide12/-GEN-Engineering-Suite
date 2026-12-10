use enums::common::generation::common_mesh_model::CommonMeshModel as CommonMeshModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_mesh::generate_mesh_request_builder::GenerateMeshRequestBuilder;
use crate::generate::generate_mesh::mesh_generation_draft_or_request::MeshGenerationDraftOrRequest;
use crate::generate::generate_mesh::mesh_generation_request::MeshGenerationRequest;
use crate::generate::generate_mesh::providers::genart::build_common::build_genart_omni_mesh_request;
use crate::generate::generate_mesh::providers::genart::tripo3d_h3p1::request::GenArtTripo3dH3p1RequestState;

pub fn build_genart_tripo3d_h3p1(builder: GenerateMeshRequestBuilder) -> Result<MeshGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_mesh_request(builder, CommonMeshModelEnum::Tripo3dH3p1)?;
  let state = GenArtTripo3dH3p1RequestState { request };
  Ok(MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::GenArtTripo3dH3p1(state)))
}
