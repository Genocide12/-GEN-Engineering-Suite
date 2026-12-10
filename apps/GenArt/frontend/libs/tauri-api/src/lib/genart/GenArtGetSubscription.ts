import { invoke } from "@tauri-apps/api/core";
import { CommandResult } from "../common/CommandStatus";

export interface GenArtGetSubscriptionSuccess extends CommandResult {
  payload: GenArtGetSubscriptionPayload;
}

export interface GenArtGetSubscriptionPayload {
  active_subscription?: ActiveSubscriptionInfo
}

export interface ActiveSubscriptionInfo {
  subscription_token: string,
  product_slug: string,
  namespace: string,
  next_bill_at?: string,
  subscription_end_at?: string,
}

export const GenArtGetSubscription = async () : Promise<GenArtGetSubscriptionSuccess> => {
  try {
    return await invoke("storyteller_get_subscription_command") as GenArtGetSubscriptionSuccess;
  } catch (error) {
    throw error;
  }
}
