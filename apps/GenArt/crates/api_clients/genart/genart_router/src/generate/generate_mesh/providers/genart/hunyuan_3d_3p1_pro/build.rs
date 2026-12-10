use enums::common::generation::common_mesh_model::CommonMeshModel as CommonMeshModelEnum;

use crate::errors::genart_router_error::GenArtRouterError;
use crate::generate::generate_mesh::generate_mesh_request_builder::GenerateMeshRequestBuilder;
use crate::generate::generate_mesh::mesh_generation_draft_or_request::MeshGenerationDraftOrRequest;
use crate::generate::generate_mesh::mesh_generation_request::MeshGenerationRequest;
use crate::generate::generate_mesh::providers::genart::build_common::build_genart_omni_mesh_request;
use crate::generate::generate_mesh::providers::genart::hunyuan_3d_3p1_pro::request::GenArtHunyuan3d3p1ProRequestState;

pub fn build_genart_hunyuan_3d_3p1_pro(builder: GenerateMeshRequestBuilder) -> Result<MeshGenerationDraftOrRequest, GenArtRouterError> {
  let request = build_genart_omni_mesh_request(builder, CommonMeshModelEnum::Hunyuan3d3p1Pro)?;
  let state = GenArtHunyuan3d3p1ProRequestState { request };
  Ok(MeshGenerationDraftOrRequest::Request(MeshGenerationRequest::GenArtHunyuan3d3p1Pro(state)))
}
