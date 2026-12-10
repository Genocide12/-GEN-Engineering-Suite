import { invoke } from "@tauri-apps/api/core";
import { CommandResult } from "../common/CommandStatus";

export interface GenArtGetCreditsSuccess extends CommandResult {
  payload: GenArtGetCreditsPayload;
}

export interface GenArtGetCreditsPayload {
  free_credits: number,
  monthly_credits: number,
  banked_credits: number,
  sum_total_credits: number,
}

export const GenArtGetCredits = async () : Promise<GenArtGetCreditsSuccess> => {
  try {
    return await invoke("storyteller_get_credits_command") as GenArtGetCreditsSuccess;
  } catch (error) {
    throw error;
  }
}
