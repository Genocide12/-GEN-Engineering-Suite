# GEN VPN

GEN VPN is an early-stage client and management platform inside the GEN ecosystem.

## Current milestone
- Responsive PWA landing/dashboard.
- Local-only profile-link input: the page does not transmit or persist the supplied value.
- Clear separation between the web dashboard and a real VPN tunnel.
- First product milestone uses established compatible clients such as Happ and Hiddify; no proprietary VPN client is in the MVP.
- Separate price-segment products may later receive their own branded interfaces, while sharing the same backend, account system, billing and server infrastructure.

## Important security notes
- Never commit subscription URLs, VLESS/VMess/Trojan URIs, private keys, bot tokens, or user credentials.
- Do not store raw subscription URLs in browser localStorage or analytics.
- The current web page is not a VPN client and does not create a tunnel.
- A real client requires a native networking integration with a maintained Xray-compatible core, platform permission flows, secure profile storage, and independent security review.

## Planned architecture
- `apps/GENVPN`: PWA and product website.
- `clients/windows`: native Windows client (planned).
- `clients/android`: Android client (planned).
- `services/api`: account, device, and subscription API (planned).
- `services/bot`: Telegram bot (planned).
- `infra`: deployment and server provisioning (planned).

## Finance and pricing
- Open `/finance.html` for the interactive infrastructure, pricing, advertising-budget and CAC calculator.
- See `../../docs/GENVPN_FINANCIAL_MODEL.md` for infrastructure assumptions and development milestones.
- See `../../docs/GENVPN_PRICING_AND_GROWTH.md` for price segments, product strategy and customer-acquisition economics.

## Development
This directory is deployed as a static Vercel project. No build command is required.
