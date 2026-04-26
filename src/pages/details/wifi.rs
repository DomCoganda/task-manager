use crate::pages::performance::WifiInfo;
use crate::components::stat_cell::StatCell;

use kairos::{hex, Component, Palette, Widget};
use kairos::text;
use kairos::row;
use kairos::column;
use kairos::graph;
use kairos::spacer;

#[derive(Clone)]
pub struct WifiDetailPage {
    wifi: WifiInfo,
}

impl WifiDetailPage {
    pub fn new(wifi: WifiInfo) -> Self {
        WifiDetailPage { wifi }
    }
}

impl Component for WifiDetailPage {
    fn build(&self, _palette: &Palette) -> Widget {
        let send_data = self.wifi.send_history.read();
        let receive_data = self.wifi.receive_history.read();
        let send_speed = self.wifi.send_speed.get();
        let receive_speed = self.wifi.receive_speed.get();
        let interface = self.wifi.interface.get_clone();
        let adapter = self.wifi.adapter.get_clone();
        let ssid = self.wifi.ssid.get_clone();
        let ipv4 = self.wifi.ipv4.get_clone();
        let ipv6 = self.wifi.ipv6.get_clone();
        let protocol = self.wifi.protocol.get_clone();
        let dns = self.wifi.dns.get_clone();
        let band_channel = self.wifi.band_channel.get_clone();
        let signal = self.wifi.signal_strength.get();
        let link_speed = self.wifi.link_speed.get();
        let total_sent = self.wifi.total_sent.get();
        let total_received = self.wifi.total_received.get();
        let spec_string = format!("{} · {} · {}", interface, adapter, protocol);

        column![
            scrollable: false,
            width: Fill,
            height: Fill,
            background: Palette(Background),
            padding: all(Sm),
            children![
                // Header row
                row![
                    width: Fill,
                    padding: none(),
                    children![
                        text![
                            content: "Wi-Fi",
                            style: H2,
                        ],
                        spacer![
                            size: Fill,
                            orientation: Horizontal,
                        ],
                        text![
                            content: spec_string,
                            style: Label,
                        ],
                    ],
                ],
                // Two graphs side by side
                row![
                    width: Fill,
                    height: Custom(200.0),
                    padding: none(),
                    children![
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Fill,
                            padding: none(),
                            children![
                                row![
                                    width: Fill,
                                    padding: all(Custom(5.0)),
                                    children![
                                        text![
                                            content: "↑ Send",
                                        ],
                                        spacer![
                                            size: Fill, orientation:
                                            Horizontal,
                                        ],
                                        text![
                                            content: format!("{:.1} kbps", send_speed),
                                            color: hex("#9B8EC4", 1.0),
                                        ],
                                    ],
                                ],
                                graph![
                                    data: send_data,
                                    width: Fill,
                                    height: Fill,
                                    color: hex("#9B8EC4", 1.0),
                                    fill_color: hex("#9B8EC4", 1.0),
                                    fill_opacity: 0.05,
                                    bg_color: hex("#000000", 1.0),
                                    bg_opacity: 1.0,
                                    line_width: 2.0,
                                ],
                            ],
                        ],
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Fill,
                            padding: none(),
                            children![
                                row![
                                    width: Fill,
                                    padding: all(Custom(5.0)),
                                    children![
                                        text![
                                            content: "↓ Receive",
                                        ],
                                        spacer![
                                            size: Fill,
                                            orientation: Horizontal,
                                        ],
                                        text![
                                            content: format!("{:.1} Mkbps", receive_speed),
                                            color: hex("#00BFFF", 1.0),
                                        ],
                                    ],
                                ],
                                graph![
                                    data: receive_data,
                                    width: Fill,
                                    height: Fill,
                                    color: hex("#00BFFF", 1.0),
                                    fill_color: hex("#00BFFF", 1.0),
                                    fill_opacity: 0.05,
                                    bg_color: hex("#000000", 1.0),
                                    bg_opacity: 1.0,
                                    line_width: 2.0,
                                ],
                            ],
                        ],
                    ],
                ],
                // Stats grid - two columns
                row![
                    width: Fill,
                    height: Shrink,
                    padding: none(),
                    children![
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Shrink,
                            children![
                                stat_cell![
                                    title: "Interface",
                                    value: interface,
                                ],
                                stat_cell![
                                    title: "Adapter",
                                    value: adapter,
                                ],
                                stat_cell![
                                    title: "SSID",
                                    value: ssid,
                                ],
                                stat_cell![
                                    title: "Protocol",
                                    value: protocol,
                                ],
                                stat_cell![
                                    title: "Band / channel",
                                    value: band_channel,
                                ],
                            ],
                        ],
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Shrink,
                            children![
                                stat_cell![
                                    title: "IPv4 address",
                                    value: ipv4,
                                ],
                                stat_cell![
                                    title: "IPv6 address",
                                    value: ipv6,
                                ],
                                stat_cell![
                                    title: "Signal strength",
                                    value: format!("{:.0} dBm", signal),
                                ],
                                stat_cell![
                                    title: "DNS servers",
                                    value: dns,
                                ],
                            ],
                        ],
                    ],
                ],
                // Stats row at bottom
                row![
                    width: Fill,
                    padding: none(),
                    children![
                        stat_cell![
                            title: "Total sent",
                            value: format!("{:.2} GB", total_sent),
                        ],
                        stat_cell![
                            title: "Total received",
                            value: format!("{:.2} GB", total_received),
                        ],
                        stat_cell![
                            title: "Signal",
                            value: format!("{:.0} dBm", signal),
                        ],
                        stat_cell![
                            title: "Link speed",
                            value: format!("{:.1} Gbps", link_speed),
                        ],
                    ],
                ],
            ],
        ]
    }
}