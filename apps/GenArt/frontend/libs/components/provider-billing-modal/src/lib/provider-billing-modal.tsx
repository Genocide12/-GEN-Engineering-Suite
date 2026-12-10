import { Modal } from "@storyteller/ui-modal";
import { useState } from "react";
import { useShowProviderBillingModalEvent } from "@storyteller/tauri-events";
import { GenerationProvider } from "@storyteller/common";
import { GenericProviderBillingBlock } from "./others/GenericProviderBillingBlock";
import { GenArtBillingBlock } from "./genart/GenArtBillingBlock";
import { twMerge } from "tailwind-merge";

interface ProviderBillingModalProps {
  isVideoPage?: boolean;
}

export function ProviderBillingModal({
  isVideoPage = false,
}: ProviderBillingModalProps) {
  const [showModal, setShowModal] = useState(false);
  const [provider, setProvider] = useState<GenerationProvider>(
    GenerationProvider.GenArt,
  );

  useShowProviderBillingModalEvent(async (event) => {
    console.log(
      "Show provider billing modal event received from Tauri:",
      event,
    );
    setProvider(event.provider);
    setShowModal(true);
  });

  let block;

  switch (provider) {
    case GenerationProvider.Fal:
    case GenerationProvider.Grok:
    case GenerationProvider.Midjourney:
    case GenerationProvider.Sora:
    case GenerationProvider.WorldLabs:
    case GenerationProvider.Higgsfield:
    case GenerationProvider.Krea:
    case GenerationProvider.Leonardo:
    case GenerationProvider.Magnific:
    case GenerationProvider.Openart:
    case GenerationProvider.Picsart:
    case GenerationProvider.Pixverse:
    case GenerationProvider.Runway:
      // NB: We're just going to ask users to set up billing on the provider's website.
      block = <GenericProviderBillingBlock provider={provider} />;
      break;
    case GenerationProvider.GenArt:
      block = <GenArtBillingBlock isVideoPage={isVideoPage} />;
      break;
  }

  const isGenArt = provider === GenerationProvider.GenArt;

  return (
    <Modal
      isOpen={showModal}
      onClose={() => {
        setShowModal(false);
      }}
      className={twMerge(
        "rounded-none border transition-all duration-300 overflow-y-auto",
        isGenArt
          ? "max-w-screen-xl max-h-[90vh] border-white/15 bg-[#101014]"
          : "max-w-2xl max-h-[500px] border-ui-panel-border bg-ui-panel",
      )}
      childPadding={!isGenArt}
      showClose={true}
    >
      <div
        className={twMerge(
          "flex flex-col items-center justify-center",
          isGenArt ? "h-full w-full" : "gap-6 p-6",
        )}
      >
        {block}
      </div>
    </Modal>
  );
}

export default ProviderBillingModal;
