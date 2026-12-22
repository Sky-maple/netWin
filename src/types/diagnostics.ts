export type DiagnosticToolId =
  | 'ping'
  | 'tracert'
  | 'pathping'
  | 'nslookup'
  | 'ipconfig'
  | 'arp'
  | 'route'
  | 'netstat'
  | 'test_net_connection'
  | 'get_net_tcp_connection'
  | 'get_net_ip_configuration'

export type DnsRecordType = 'A' | 'AAAA' | 'CNAME' | 'MX' | 'NS' | 'TXT' | 'PTR' | 'SOA' | 'ANY'

export type DiagnosticRequest =
  | {
      tool: 'ping'
      target: string
      count: number
      timeout_ms: number
      ipv4_only: boolean
      ipv6_only: boolean
      packet_size?: number | null
    }
  | {
      tool: 'tracert'
      target: string
      max_hops: number
      resolve_names: boolean
      timeout_ms: number
    }
  | {
      tool: 'pathping'
      target: string
      max_hops: number
      resolve_names: boolean
      queries: number
    }
  | {
      tool: 'nslookup'
      domain: string
      dns_server?: string | null
      record_type: DnsRecordType
    }
  | {
      tool: 'ipconfig'
      mode: 'summary' | 'all' | 'display_dns' | 'flush_dns'
      confirmed: boolean
    }
  | {
      tool: 'arp'
      mode: 'list_all'
    }
  | {
      tool: 'route'
      mode: 'print_all' | 'print_ipv4' | 'print_ipv6'
    }
  | {
      tool: 'netstat'
      proto: 'all' | 'tcp' | 'udp'
      show_pid: boolean
      numeric: boolean
    }
  | {
      tool: 'test_net_connection'
      target: string
      port?: number | null
      diagnose_routing: boolean
    }
  | {
      tool: 'get_net_tcp_connection'
      state_filter?: string | null
      local_port?: number | null
    }
  | {
      tool: 'get_net_ip_configuration'
    }

export interface StreamChunkEvent {
  execution_id: string
  stream: 'stdout' | 'stderr' | 'meta'
  text: string
}

export interface MetricItem {
  label: string
  value: string
}

export interface ParsedSummary {
  headline: string
  metrics: MetricItem[]
  error_hints: string[]
}

export interface CommandExecutionResult {
  execution_id: string
  tool: string
  command_line: string
  target: string
  stdout: string
  stderr: string
  exit_code: number | null
  duration_ms: number
  timed_out: boolean
  cancelled: boolean
  truncated: boolean
  parsed_summary: ParsedSummary
  created_at: string
}

export interface CommandHistoryRow {
  id: string
  tool: string
  command_line: string
  target: string
  status: string
  exit_code: number | null
  duration_ms: number
  stdout: string
  stderr: string
  headline: string
  error_hints: string[]
  created_at: string
}
