import { useState, useEffect } from "react";
import { LoaderCircleIcon } from "lucide-react";
import { Button } from "@storyteller/ui-button";

import { UsersApi } from "@storyteller/api";
import { UserInfo } from "@storyteller/api";
import { useLoginModalStore } from "@storyteller/ui-login-modal";
import { invoke } from "@tauri-apps/api/core";

const usersApi = new UsersApi();

export interface GenArtAccountBlockProps {
  globalAccountLogoutCallback: () => void;
}

export const GenArtAccountBlock = ({
  globalAccountLogoutCallback,
}: GenArtAccountBlockProps) => {
  const { triggerRecheck } = useLoginModalStore();
  const [genartSession, setGenArtSession] = useState<UserInfo | undefined>(
    undefined
  );
  const [isLoggedIn, setIsLoggedIn] = useState<boolean>(false);
  const [isCheckingGenArtSession, setIsCheckingGenArtSession] =
    useState(false);

  useEffect(() => {
    const fetchSession = async () => {
      setIsCheckingGenArtSession(true);
      try {
        const result = await usersApi.GetSession();
        console.log(">>> result", result);
        setGenArtSession(result?.data?.user);
        setIsLoggedIn(result?.data?.loggedIn || false);
      } catch (e) {
        console.error("Error fetching GenArt session", e);
        setGenArtSession(undefined);
        setIsLoggedIn(false);
      } finally {
        setIsCheckingGenArtSession(false);
      }
    };
    void fetchSession();
  }, []);

  const handleGenArtButton = async () => {
    if (isCheckingGenArtSession) return;
    if (isLoggedIn) {
      setIsCheckingGenArtSession(true);
      await usersApi.Logout();
      setGenArtSession(undefined);
      setIsLoggedIn(false);
      setIsCheckingGenArtSession(false);
      globalAccountLogoutCallback(); // TODO: This resets the old global application state


      triggerRecheck(); // Trigger modal to recheck session and potentially open

      await invoke("storyteller_purge_credentials_command");

    } else {
      triggerRecheck(); // Open login modal instead of redirecting
    }
  };

  return (
    <div className="flex items-center justify-between gap-3">
      <div className="flex min-w-0 flex-col gap-0.5">
        <p className="font-mono text-[11px] font-semibold uppercase tracking-[0.12em]">
          GenArt account
        </p>
        <p className="truncate text-sm font-medium text-base-fg/80">
          {genartSession?.display_name || "Not logged in"}
        </p>
      </div>
      <Button
        variant={
          isCheckingGenArtSession
            ? "secondary"
            : isLoggedIn
            ? "destructive"
            : "primary"
        }
        className="h-9 shrink-0 px-3"
        onClick={handleGenArtButton}
        disabled={isCheckingGenArtSession}
      >
        {isCheckingGenArtSession ? (
          <LoaderCircleIcon className="animate-spin text-sm" />
        ) : isLoggedIn ? (
          "Log Out"
        ) : (
          "Log In"
        )}
      </Button>
    </div>
  );
};
