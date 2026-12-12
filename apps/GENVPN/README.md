# GEN VPN

GEN VPN is an early-stage client and management platform inside the GEN ecosystem.

## Current milestone
- Responsive PWA landing/dashboard.
- Local-only profile-link input: the page does not transmit or persist the supplied value.
- Clear separation between the web dashboard and a real VPN tunnel.
- Planned native clients: Windows and Android first; iOS requires a separate Network Extension implementation.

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

## Finance model
- Open `/finance.html` for the interactive infrastructure cost calculator.
- See `../../docs/GENVPN_FINANCIAL_MODEL.md` for assumptions, source prices, architecture and development milestones.

## Development
This directory is deployed as a static Vercel project. No build command is required.
