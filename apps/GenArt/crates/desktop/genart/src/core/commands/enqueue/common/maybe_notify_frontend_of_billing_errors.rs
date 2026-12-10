use crate::core::commands::enqueue::generate_error::{BillingIssueReason, BillingProvider, GenerateError, ProviderFailureReason};
use crate::core::events::functional_events::show_provider_billing_modal_event::ShowProviderBillingModalEvent;
use enums::common::generation_provider::GenerationProvider;
use log::warn;
use genart_client::error::api_error::ApiError;
use genart_client::error::storyteller_error::StorytellerError;
use tauri::AppHandle;

pub async fn maybe_notify_frontend_of_billing_errors(
  app: &AppHandle,
  error: &GenerateError,
) {
  match error {
    GenerateError::BillingIssue(reason) => {
      billing_error(app, reason);
    }
    GenerateError::ProviderFailure(reason) => {
      provider_billing_error(app, reason);
    }
    _ => {
      // Do nothing for other types of errors
    }
  }
}

fn billing_error(
  app: &AppHandle,
  reason: &BillingIssueReason,
) {
  let provider = match reason.provider {
    BillingProvider::GenArt => GenerationProvider::GenArt,
    BillingProvider::Fal => GenerationProvider::Fal,
    BillingProvider::Kinovi => GenerationProvider::GenArt, // NB: We don't support Kinovi yet.
    BillingProvider::Midjourney => GenerationProvider::Midjourney,
    BillingProvider::Sora => GenerationProvider::Sora,
  };
  warn!("Billing issue with: {:?}", provider);
  ShowProviderBillingModalEvent::send_for_provider(provider, app);
}

fn provider_billing_error(
  app: &AppHandle,
  error: &ProviderFailureReason,
) {
  let provider;
  
  match error {
    ProviderFailureReason::StorytellerError(StorytellerError::Api(ApiError::PaymentRequired(reason))) => {
      warn!("Billing issue with GenArt/Storyteller: {}", reason);
      provider = GenerationProvider::GenArt;
    }
    _ => {
      return;
    }
  }
  
  ShowProviderBillingModalEvent::send_for_provider(provider, app);
}
