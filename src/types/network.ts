export interface PrivilegeStatus {
  is_elevated: boolean;
  os_platform: string;
  user_note: string;
}

export interface Ipv4Entry {
  address: string;
  prefix_length: number;
  subnet_mask: string;
}

export interface NetworkAdapterInfo {
  index: number;
  name: string;
  description: string;
  adapter_type: string;
  status: string;
  mac_address: string;
  ipv4_addresses: Ipv4Entry[];
  ipv6_addresses: string[];
  gateways: string[];
  dns_servers: string[];
  dhcp_enabled: boolean;
  transmit_link_speed_bps: number;
  receive_link_speed_bps: number;
  rx_bytes: number;
  tx_bytes: number;
  is_loopback: boolean;
}

export interface NetworkOverview {
  is_connected: boolean;
  primary_adapter: string | null;
  primary_ipv4: string | null;
  primary_gateway: string | null;
  dns_servers: string[];
  active_adapter_count: number;
  total_adapter_count: number;
}

export interface RouteEntry {
  destination: string;
  netmask: string;
  gateway: string;
  interface_index: number;
  metric: number;
  route_type: string;
  protocol: string;
}

export interface ArpEntry {
  interface_index: number;
  ip_address: string;
  mac_address: string;
  entry_type: string;
}

export interface InterfaceTrafficCounter {
  index: number;
  alias: string;
  rx_bytes: number;
  tx_bytes: number;
  link_speed_bps: number;
}

export interface TrafficSnapshot {
  timestamp_ms: number;
  total_rx_bytes: number;
  total_tx_bytes: number;
  interfaces: InterfaceTrafficCounter[];
}

export interface ConnectionEntry {
  protocol: string;
  local_address: string;
  local_port: number;
  remote_address: string;
  remote_port: number;
  state: string;
  pid: number;
  process_name: string;
}
