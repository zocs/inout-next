# Sharing addresses and QR

[0.1.1](distribution/0.1.1.md) shows the actual bound port and explicit primary address/QR. Presentation choices do not change the listener or authentication policy.

## Current behavior

Native/CLI startup prefers5050 and retries at most20 consecutive ports only on address-in-use errors. Tauri/CLI report the actual port; Slint's structured checked-start API exposes a requested-port conflict. Desktop defaults to LAN sharing, while an explicit local-only start has no LAN QR candidates.

The host returns ordered, labelled IPv4 endpoints. Linux/Android use available interface facts for Wi-Fi, wired and virtual classification; unavailable facts stay unknown. Loopback, unspecified, link-local, multicast and broadcast addresses are excluded from the LAN list. Loopback remains a separate local-manager address.

The browser/Tauri panel shows a large static QR and primary address first, folds secondary addresses and allows explicit switching. A valid current selection remains stable during the session; removed/invalid choices are forgotten. QR enlargement is keyboard-accessible and restores trigger focus. Copy/QR retain the full URL even when the visible label is compact. URL-only QR never contains the access key.

Native address opening/copying accepts only active owned host addresses from the main window. Remote HTTP managers expose no native activation or privileges. Address availability does not establish receiving-device reachability.

## Planned recommendation and events

Retain explicit user choice, confirmed hotspots, recent physical-network changes and successful remote-use feedback, with stable fallback and concise connection labels. Virtual/VPN interfaces must not silently displace a valid explicit choice. Add platform-specific event subscriptions and permission degradation handling; current start-time snapshots are not continuous network monitoring.

Validate classification/events separately on each platform, then real two-device Wi-Fi scanning/transfers, minimum/current OS and permission denial/revocation. Emulator/browser QR decoding does not establish physical scan quality or device performance. iOS local-network/IPv6 and physical Android background/energy remain independent gates.

See [requirements](requirements.md), [modules](modules.md), [platforms](platforms.md) and [design](../DESIGN.md).

Alpha.1’s native desktop layout places the preferred connection QR/actions beside selection when width permits; Start expands the QR with optional motion. Presentation follows actual host state and honors Reduce motion. Per-address QR and preferred-address selection do not restart the listener or bypass permissions. iOS physical local-network/IPv6 acceptance remains open.
