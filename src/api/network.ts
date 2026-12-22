import { invokeSafe } from './tauri'
import type {
  ArpEntry,
  ConnectionEntry,
  NetworkAdapterInfo,
  NetworkOverview,
  PrivilegeStatus,
  RouteEntry,
  TrafficSnapshot,
} from '@/types/network'

export const networkApi = {
  getPrivilegeStatus: () => invokeSafe<PrivilegeStatus>('get_system_privilege'),
  getOverview: () => invokeSafe<NetworkOverview>('get_network_overview'),
  getAdapters: () => invokeSafe<NetworkAdapterInfo[]>('get_network_adapters'),
  getRoutes: () => invokeSafe<RouteEntry[]>('get_routes'),
  getArpEntries: () => invokeSafe<ArpEntry[]>('get_arp_entries'),
  getLiveTraffic: () => invokeSafe<TrafficSnapshot>('get_live_traffic'),
  getConnections: () => invokeSafe<ConnectionEntry[]>('get_network_connections'),
}
