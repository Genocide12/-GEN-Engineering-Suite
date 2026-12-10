use crate::core::state::genart_usage_tracker::genart_usage_tracker_data::GenArtUsageTrackerData;
use std::sync::{Arc, LockResult, RwLock};
use log::{error, warn};
use crate::core::genart_error::GenArtError;
use crate::core::state::genart_usage_tracker::genart_usage_type::{GenArtUsagePage, GenArtUsageType};

/// Track generation volume so we know which areas to focus efforts on.
/// But also note: https://en.wikipedia.org/wiki/Survivorship_bias
#[derive(Clone)]
pub struct GenArtUsageTracker {
  data: Arc<RwLock<GenArtUsageTrackerData>>,
}


impl GenArtUsageTracker {
  pub fn new() -> Self {
    Self {
      data: Arc::new(RwLock::new(GenArtUsageTrackerData::new())),
    }
  }
  
  pub fn record_image_generation(&self, num_images: u16, usage_type: GenArtUsageType, page: GenArtUsagePage) -> Result<(), GenArtError> {
    let mut data = self.get()?;
    data.total_generation_count += num_images;
    data.image_generation_count += num_images;
    match usage_type {
      GenArtUsageType::TextToResult => {
        data.text_to_image_count += num_images;
      }
      GenArtUsageType::ImageToResult => {
        data.image_to_image_count += num_images;
      }
      GenArtUsageType::Other => {}
    }
    match page {
      GenArtUsagePage::ImagePage => {
        data.image_page_prompt_count += num_images;
      }
      GenArtUsagePage::EditPage => {
        data.edit_page_prompt_count += num_images;
      }
      GenArtUsagePage::StagePage => {
        data.stage_page_prompt_count += num_images;
      }
      GenArtUsagePage::OtherPage => {
        data.other_page_prompt_count += num_images;
      }
      GenArtUsagePage::VideoPage => {} // NB: Does not generate images.
      GenArtUsagePage::ObjectPage => {} // NB: Does not generate images.
    }
    self.set(data)?;
    Ok(())
  }
  
  pub fn record_video_generation(&self, num_videos: u16, usage_type: GenArtUsageType, page: GenArtUsagePage) -> Result<(), GenArtError> {
    let mut data = self.get()?;
    data.total_generation_count += num_videos;
    data.video_generation_count += num_videos;
    match usage_type {
      GenArtUsageType::TextToResult => {
        data.text_to_video_count += num_videos;
      }
      GenArtUsageType::ImageToResult => {
        data.image_to_video_count += num_videos;
      }
      GenArtUsageType::Other => {}
    }
    match page {
      GenArtUsagePage::VideoPage => {
        data.video_page_prompt_count += num_videos;
      }
      GenArtUsagePage::OtherPage => {
        data.other_page_prompt_count += num_videos;
      }
      GenArtUsagePage::ImagePage => {} // NB: Does not generate videos.
      GenArtUsagePage::EditPage => {} // NB: Does not generate videos.
      GenArtUsagePage::StagePage => {} // NB: Does not generate videos.
      GenArtUsagePage::ObjectPage => {} // NB: Does not generate videos.
    }
    self.set(data)?;
    Ok(())
  }
  
  pub fn record_object_generation(&self, num_objects: u16, usage_type: GenArtUsageType, page: GenArtUsagePage) -> Result<(), GenArtError> {
    let mut data = self.get()?;
    data.total_generation_count += num_objects;
    data.object_generation_count += num_objects;
    match usage_type {
      GenArtUsageType::TextToResult => {
        data.text_to_object_count += num_objects;
      }
      GenArtUsageType::ImageToResult => {
        data.image_to_object_count += num_objects;
      }
      GenArtUsageType::Other => {}
    }
    match page {
      GenArtUsagePage::ObjectPage => {
        data.object_page_prompt_count += num_objects;
      }
      GenArtUsagePage::OtherPage => {
        data.other_page_prompt_count += num_objects;
      }
      GenArtUsagePage::ImagePage => {} // NB: Does not generate objects.
      GenArtUsagePage::VideoPage => {} // NB: Does not generate objects.
      GenArtUsagePage::EditPage => {} // NB: Does not generate objects.
      GenArtUsagePage::StagePage => {} // NB: Does not generate objects.
    }
    self.set(data)?;
    Ok(())
  }
  
  pub fn get(&self) -> Result<GenArtUsageTrackerData, GenArtError> {
    match self.data.read() {
      Ok(data) => Ok(data.clone()),
      Err(err) => {
        error!("Lock read error: {:?}", err);
        Err(GenArtError::RwLockReadError)
      }
    }
  }
  
  fn set(&self, data: GenArtUsageTrackerData) -> Result<(), GenArtError> {
    match self.data.write() {
      Ok(mut lock) => {
        *lock = data;
        Ok(())
      },
      Err(err) => {
        error!("Lock write error: {:?}", err);
        Err(GenArtError::RwLockWriteError)
      }
    }
  }
}
