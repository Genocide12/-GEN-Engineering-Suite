import { PricingContent } from "@storyteller/ui-pricing-modal";

interface GenArtBillingBlockProps {
  isVideoPage?: boolean;
}

export function GenArtBillingBlock({
  isVideoPage = false,
}: GenArtBillingBlockProps) {
  const title = isVideoPage
    ? "Video Generation is Resource Intensive"
    : "Subscribe for Credits to Generate";

  const subtitle = isVideoPage
    ? `Creating high-quality videos requires significant computing power. 
       To generate more, you can subscribe to GenArt or buy GenArt credits. 
       You can also add 3rd party providers and use your existing services.
       Your support helps us keep building and improving GenArt! 
       We're building the image and video tool that you can own forever.`
    : `To generate more, subscribe to GenArt or buy credits. 
       You can also add 3rd party providers and use your existing services.
       Your support helps fund open source development and keeps GenArt improving! 
       We're building the creative tool that you can own forever.`;

  return (
    <div className="w-full">
      <PricingContent title={title} subtitle={subtitle} />
    </div>
  );
}
