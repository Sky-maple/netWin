import type { DiagnosticRequest, DiagnosticToolId } from '@/types/diagnostics'

export interface CommandParamDoc {
  flag: string
  description: string
}

export interface CommandQuizItem {
  question: string
  options: string[]
  answerIndex: number
  explanation: string
}

export interface CommandGuide {
  id: DiagnosticToolId
  name: string
  category: '基础连通' | '路径与DNS' | '配置与路由' | '连接与端口' | 'PowerShell'
  summary: string
  scenarios: string[]
  syntax: string
  params: CommandParamDoc[]
  examples: { cmd: string; note: string }[]
  outputGuide: string[]
  commonErrors: { error: string; cause: string }[]
  quickPreset: DiagnosticRequest
  quiz: CommandQuizItem[]
}

export const COMMAND_GUIDES: CommandGuide[] = [
  {
    id: 'ping',
    name: 'ping',
    category: '基础连通',
    summary: '基于 ICMP Echo Request/Reply 检测本机与目标主机之间的三层连通性、往返时延 (RTT) 与丢包率。',
    scenarios: [
      '验证本机 TCP/IP 协议栈是否正常 (ping 127.0.0.1)',
      '检测本机到默认网关的局域网链路是否畅通',
      '判断目标服务器是否在线及网络抖动/丢包情况',
      '配合 -l 检测路径 MTU 与分片问题',
    ],
    syntax: 'ping [-4 | -6] [-n count] [-w timeout_ms] [-l size] <target>',
    params: [
      { flag: '-n <count>', description: '发送回显请求的次数（Windows 默认为 4 次）' },
      { flag: '-w <timeout>', description: '等待每次回复的超时时间（毫秒）' },
      { flag: '-4 / -6', description: '强制使用 IPv4 或 IPv6 进行探测' },
      { flag: '-l <size>', description: '指定发送缓冲区大小（字节，最大常用于测试 MTU）' },
    ],
    examples: [
      { cmd: 'ping -n 4 -w 2000 223.5.5.5', note: '向阿里公共 DNS 发送 4 个探测包，超时 2 秒' },
      { cmd: 'ping -4 -n 6 www.baidu.com', note: '强制通过 IPv4 解析并测试百度连通性' },
    ],
    outputGuide: [
      'TTL (Time To Live)：每经过一个三层路由器减 1，可用于粗略估算经过的跳数与对端系统类型（Linux 常为 64，Windows 常为 128）。',
      '时间=xxms：数据包从发出到收到回复的往返时延 (RTT)，内网通常 < 5ms，国内公网通常 10~80ms。',
      '丢失 = 0 (0% 丢失)：链路稳定无丢包；出现间歇性丢包通常表示拥塞或无线信号干扰。',
    ],
    commonErrors: [
      { error: '请求超时 (Request timed out)', cause: '对端主机禁用了 ICMP 入站（如 Windows 防火墙默认阻止 Ping），或中间路由丢弃了响应包。' },
      { error: 'Ping 请求找不到主机', cause: 'DNS 无法将该域名解析为 IP，需先排查 nslookup 与本机 DNS 配置。' },
      { error: '无法访问目标主机 (Destination host unreachable)', cause: '同网段 ARP 无法解析目标 MAC，或本地路由器无到达目标网段的路由。' },
    ],
    quickPreset: {
      tool: 'ping',
      target: '223.5.5.5',
      count: 4,
      timeout_ms: 2000,
      ipv4_only: true,
      ipv6_only: false,
    },
    quiz: [
      {
        question: '在 Windows 中，若只想发送 5 个 ICMP 探测包而不是默认的 4 个，应使用哪个参数？',
        options: ['-c 5', '-n 5', '-t 5', '-w 5'],
        answerIndex: 1,
        explanation: 'Linux 使用 -c，而 Windows 的 ping.exe 使用 -n <count> 指定发送次数。',
      },
      {
        question: 'Ping 某公网 IP 显示“请求超时”，以下哪种判断最准确？',
        options: [
          '目标服务器必然已关机',
          '本机网卡物理断开',
          '可能是对端防火墙禁止了 ICMP 回显，需结合端口检测进一步确认',
          '一定是 DNS 解析失败',
        ],
        answerIndex: 2,
        explanation: '很多云主机和 Windows 防火墙默认拦截 ICMP Echo，IP 不可 Ping 并不绝对代表 TCP 端口不通。',
      },
    ],
  },
  {
    id: 'tracert',
    name: 'tracert',
    category: '路径与DNS',
    summary: '利用逐跳递增 IP TTL 值触发沿途路由器返回 ICMP Time Exceeded，从而绘制从本机到目标的每一跳路由路径。',
    scenarios: [
      '定位跨网段或公网访问中断具体发生在哪一跳路由器',
      '排查网络绕行、高延迟发生在内网出口还是运营商骨干网',
    ],
    syntax: 'tracert [-d] [-h max_hops] [-w timeout_ms] <target>',
    params: [
      { flag: '-d', description: '不将中间跃点 IP 反解为主机名（显著加快追踪速度）' },
      { flag: '-h <max_hops>', description: '最大跃点数（默认 30 跳）' },
      { flag: '-w <timeout>', description: '等待每个回复的超时时间（毫秒）' },
    ],
    examples: [
      { cmd: 'tracert -d -h 20 223.5.5.5', note: '跳过反向 DNS 解析，快速追踪到 223.5.5.5 的路由路径' },
    ],
    outputGuide: [
      '每一行代表一跳三层设备，连续显示 3 次探测耗时 (ms)。',
      '第 1 跳通常是本机默认网关（如 192.168.1.1）。',
      '若某一跳显示 * * * 但下一跳恢复正常延迟，说明该路由器屏蔽了 ICMP 超时回复，并非真实故障。',
    ],
    commonErrors: [
      { error: '从第 N 跳起全部显示 * * *', cause: '数据包在第 N 跳之后无法到达目标或回程路由被策略拦截。' },
    ],
    quickPreset: {
      tool: 'tracert',
      target: '223.5.5.5',
      max_hops: 20,
      resolve_names: false,
      timeout_ms: 2000,
    },
    quiz: [
      {
        question: 'tracert 追踪路径时为什么推荐加上 -d 参数？',
        options: [
          '删除本地路由缓存',
          '禁用对每跳路由器 IP 的 PTR 反向域名解析，大幅提速',
          '强制走 UDP 协议',
          '仅显示丢包率',
        ],
        answerIndex: 1,
        explanation: '不做反向 DNS 解析可以避免每跳等待 PTR 查询超时，使路径输出更快。',
      },
    ],
  },
  {
    id: 'pathping',
    name: 'pathping',
    category: '路径与DNS',
    summary: '结合 ping 与 tracert 的能力，先定位路径全部跃点，再对每一跳连续发包统计各节点真实丢包率。',
    scenarios: [
      '精确定位网络间歇性丢包发生在哪台中间路由器或链路',
    ],
    syntax: 'pathping [-n] [-h max_hops] [-q queries] [-p period_ms] <target>',
    params: [
      { flag: '-n', description: '不将地址解析为主机名' },
      { flag: '-h <hops>', description: '最大跃点数' },
      { flag: '-q <queries>', description: '对每一跳发送的查询次数' },
    ],
    examples: [
      { cmd: 'pathping -n -h 15 -q 10 223.5.5.5', note: '快速统计到 223.5.5.5 每跳节点的丢包率' },
    ],
    outputGuide: [
      '上半部分列出路径跃点，下半部分列出每跳的“已丢失/已发送 = 百分比”。',
      '重点对比相邻两跳的丢包率差值，区分路由器自身限速与真实链路丢包。',
    ],
    commonErrors: [
      { error: '执行时间较长', cause: '每跳默认探测 100 次会导致耗时数十秒，实验时可适当降低 -q 参数。' },
    ],
    quickPreset: {
      tool: 'pathping',
      target: '223.5.5.5',
      max_hops: 15,
      resolve_names: false,
      queries: 10,
    },
    quiz: [
      {
        question: '相比 tracert，pathping 最核心的优势是什么？',
        options: [
          '可以修改默认网关',
          '能持续统计路径上每个节点的丢包率，识别问题节点',
          '可以抓取 HTTP 明文报文',
          '不需要三层路由即可工作',
        ],
        answerIndex: 1,
        explanation: 'pathping 先追踪跳数，再针对每跳统计多次探测的丢包率，适合排查间歇性丢包。',
      },
    ],
  },
  {
    id: 'nslookup',
    name: 'nslookup',
    category: '路径与DNS',
    summary: '向本机默认或指定的 DNS 服务器发起域名解析查询，支持 A、AAAA、MX、NS、TXT、CNAME 等记录类型。',
    scenarios: [
      '验证域名是否能被正确解析为 IPv4/IPv6 地址',
      '对比本机默认 DNS 与公共 DNS (223.5.5.5 / 8.8.8.8) 返回结果是否一致',
      '查询企业邮件服务器 MX 记录或域名别名 CNAME',
    ],
    syntax: 'nslookup -type=<A|AAAA|CNAME|MX|NS|TXT> <domain> [dns_server]',
    params: [
      { flag: '-type=<TYPE>', description: '指定查询的 DNS 记录类型（如 A、AAAA、MX、TXT）' },
      { flag: '[dns_server]', description: '可选，临时指定用于本次查询的 DNS 服务器 IP' },
    ],
    examples: [
      { cmd: 'nslookup -type=A www.baidu.com 223.5.5.5', note: '指定向 223.5.5.5 查询百度的 A 记录' },
      { cmd: 'nslookup -type=MX qq.com', note: '查询 qq.com 的邮件交换服务器记录' },
    ],
    outputGuide: [
      'Server / Address：实际响应本次查询的 DNS 服务器。',
      'Non-authoritative answer（非权威应答）：说明该结果来自 DNS 缓存而非主域名权威服务器，属正常现象。',
    ],
    commonErrors: [
      { error: 'DNS request timed out', cause: '本机到该 DNS 服务器的 UDP/53 端口通信超时。' },
      { error: "can't find ...: Non-existent domain", cause: '域名拼写错误或该域名在 DNS 中未配置相应记录 (NXDOMAIN)。' },
    ],
    quickPreset: {
      tool: 'nslookup',
      domain: 'www.baidu.com',
      dns_server: '223.5.5.5',
      record_type: 'A',
    },
    quiz: [
      {
        question: '若怀疑本地路由器 DNS 缓存污染，想临时用 223.5.5.5 验证域名解析，正确命令是？',
        options: [
          'nslookup 223.5.5.5 www.example.com',
          'nslookup -type=A www.example.com 223.5.5.5',
          'ping 223.5.5.5 www.example.com',
          'ipconfig /dns 223.5.5.5',
        ],
        answerIndex: 1,
        explanation: 'nslookup 的第二个位置参数可临时指定要查询的 DNS 服务器 IP。',
      },
    ],
  },
  {
    id: 'ipconfig',
    name: 'ipconfig',
    category: '配置与路由',
    summary: '查看 Windows 所有网络适配器的 IP 地址、子网掩码、默认网关、MAC 地址、DHCP 租约与 DNS 缓存。',
    scenarios: [
      '确认本机获取到的真实 IPv4/IPv6、子网掩码和默认网关',
      '检查是否出现 169.254.x.x (APIPA) 自动私有地址导致无法上网',
      '查看或刷新本机 DNS 解析缓存',
    ],
    syntax: 'ipconfig [/all | /displaydns | /flushdns]',
    params: [
      { flag: '无参数', description: '显示各活动网卡的 IPv4/IPv6、子网掩码与默认网关概要' },
      { flag: '/all', description: '显示完整配置：物理地址 (MAC)、DHCP 启用状态、租约时间、DNS 服务器列表' },
      { flag: '/displaydns', description: '查看当前缓存于本机 DNS Client 服务中的解析条目' },
      { flag: '/flushdns', description: '清空本机 DNS 解析缓存（状态变更操作，需二次确认）' },
    ],
    examples: [
      { cmd: 'ipconfig /all', note: '查看本机全部网卡 MAC、DHCP 与 DNS 服务器详情' },
    ],
    outputGuide: [
      '物理地址：即网卡 MAC 地址（48 位十六进制）。',
      'DHCP 已启用 = 是：表示 IP 由路由器/DHCP 服务器动态下发。',
      '169.254.x.x：表示未能从 DHCP 服务器获取地址，属于局域网二层或 DHCP 故障信号。',
    ],
    commonErrors: [
      { error: '媒体已断开连接 (Media disconnected)', cause: '网线未插紧、Wi-Fi 未关联或虚拟网卡未启用。' },
    ],
    quickPreset: {
      tool: 'ipconfig',
      mode: 'all',
      confirmed: false,
    },
    quiz: [
      {
        question: '当 Windows 网卡启用 DHCP 但无法联系到 DHCP 服务器时，系统会自动分配哪个网段的备用 IP？',
        options: ['192.168.0.0/16', '10.0.0.0/8', '169.254.0.0/16 (APIPA)', '172.16.0.0/12'],
        answerIndex: 2,
        explanation: '169.254.0.0/16 是链路本地自动专用 IP (APIPA)，出现它通常意味着 DHCP 获取失败。',
      },
    ],
  },
  {
    id: 'arp',
    name: 'arp',
    category: '配置与路由',
    summary: '查看本机 ARP (Address Resolution Protocol) 缓存表，即局域网内 IPv4 地址与 MAC 物理地址的映射关系。',
    scenarios: [
      '核实默认网关 IP 对应的 MAC 地址是否真实（排查 ARP 欺骗）',
      '确认同一局域网设备二层通信是否已完成地址解析',
    ],
    syntax: 'arp -a',
    params: [{ flag: '-a', description: '列出所有网络接口当前缓存的 IP-MAC 映射表' }],
    examples: [{ cmd: 'arp -a', note: '显示本机所有接口的动态与静态 ARP 表项' }],
    outputGuide: [
      '动态 (Dynamic)：通过局域网 ARP 广播自动学习并会定期老化过期。',
      '静态 (Static)：系统保留地址（如组播 224.x.x.x、广播 255.255.255.255）或人工绑定项。',
    ],
    commonErrors: [
      { error: '两个不同 IP 对应同一未知 MAC', cause: '可能存在 ARP 欺骗/中间人劫持，或局域网内接入了未授权代理设备。' },
    ],
    quickPreset: {
      tool: 'arp',
      mode: 'list_all',
    },
    quiz: [
      {
        question: 'ARP 协议的核心作用是？',
        options: [
          '将域名解析为 IP 地址',
          '将已知的 IPv4 地址解析为同网段目标设备的 MAC 物理地址',
          '分配动态 IP 地址',
          '检测 TCP 端口开放状态',
        ],
        answerIndex: 1,
        explanation: 'ARP 工作在二层与三层之间，负责将局域网 IP 映射为帧转发所需的 MAC 地址。',
      },
    ],
  },
  {
    id: 'route',
    name: 'route',
    category: '配置与路由',
    summary: '查看本机操作系统内核路由表，分析数据包如何根据目标网段、掩码、网关、接口和跃点数 (Metric) 进行转发决策。',
    scenarios: [
      '排查双网卡或 VPN 接入后流量未走预期网关的问题',
      '确认 0.0.0.0/0 默认路由指向哪张网卡与网关',
    ],
    syntax: 'route print [-4 | -6]',
    params: [
      { flag: 'print', description: '打印完整路由表（包含接口列表、IPv4 路由表、IPv6 路由表）' },
      { flag: '-4 / -6', description: '仅查看 IPv4 或 IPv6 路由表' },
    ],
    examples: [{ cmd: 'route print -4', note: '仅输出本机 IPv4 活动路由与永久路由' }],
    outputGuide: [
      '网络目标 0.0.0.0 / 掩码 0.0.0.0：默认路由（兜底出口），跃点数 Metric 越小优先级越高。',
      '在链路上 (On-link)：目标位于直连局域网，无需下一跳网关转发。',
    ],
    commonErrors: [
      { error: '存在多条 0.0.0.0 默认路由导致出网异常', cause: '有线网卡与 Wi-Fi 或 VPN 同时存在默认路由，Metric 较小的接口抢占了流量。' },
    ],
    quickPreset: {
      tool: 'route',
      mode: 'print_ipv4',
    },
    quiz: [
      {
        question: '当本机路由表中同时存在 0.0.0.0/0 和 10.10.0.0/16 两条路由，访问 10.10.1.5 时会优先匹配哪条？',
        options: [
          '0.0.0.0/0，因为它是默认路由',
          '10.10.0.0/16，遵循最长前缀匹配原则 (LPM)',
          '随机选择一条',
          '只比较 Metric，不看掩码长度',
        ],
        answerIndex: 1,
        explanation: '路由器与主机转发始终先按最长前缀匹配（掩码越长越精确），掩码相同再比较 Metric。',
      },
    ],
  },
  {
    id: 'netstat',
    name: 'netstat',
    category: '连接与端口',
    summary: '查看本机当前所有活动的 TCP/UDP 网络连接、正在监听的端口以及对应的操作系统进程 PID。',
    scenarios: [
      '排查端口冲突（例如确认 80、5432、8080 端口被哪个进程占用）',
      '检查服务是否已真正启动并处于 LISTENING 状态',
      '识别可疑外连进程或大量 TIME_WAIT 状态',
    ],
    syntax: 'netstat -ano [-p TCP | UDP]',
    params: [
      { flag: '-a', description: '显示所有连接与监听端口' },
      { flag: '-n', description: '以数字 IP 和端口号显示，不做慢速域名解析' },
      { flag: '-o', description: '显示每个连接所属的进程 PID' },
      { flag: '-p <TCP|UDP>', description: '按协议过滤输出' },
    ],
    examples: [
      { cmd: 'netstat -ano -p TCP', note: '以数字格式列出全部 TCP 连接及对应进程 PID' },
    ],
    outputGuide: [
      'LISTENING：服务端进程正在该端口等待外部连接。',
      'ESTABLISHED：已完成三次握手，正在双向传输数据。',
      '127.0.0.1:端口：仅监听本地回环，外部主机无法通过网卡 IP 访问该端口！',
    ],
    commonErrors: [
      { error: '端口监听在 127.0.0.1 而非 0.0.0.0', cause: '服务绑定了仅限本机访问的地址，局域网或公网客户端无法连接。' },
    ],
    quickPreset: {
      tool: 'netstat',
      proto: 'tcp',
      show_pid: true,
      numeric: true,
    },
    quiz: [
      {
        question: '若后端数据库监听在 127.0.0.1:5432，局域网内另一台主机连接它时会发生什么？',
        options: [
          '可以正常连接',
          '连接被拒绝，因为 127.0.0.1 仅绑定本地回环接口，需改为 0.0.0.0 或内网网卡 IP',
          '会自动走默认网关转发',
          '只会影响 UDP 连接',
        ],
        answerIndex: 1,
        explanation: '监听在 127.0.0.1 的服务只接受来自本机回环接口的数据包，外部请求不会到达该 socket。',
      },
    ],
  },
  {
    id: 'test_net_connection',
    name: 'Test-NetConnection',
    category: 'PowerShell',
    summary: 'Windows PowerShell 现代网络诊断神器，一站式完成 Ping、DNS、TCP 端口三次握手探测及路由路径诊断。',
    scenarios: [
      '精确测试目标服务器指定 TCP 端口（如 80、443、5432、3389）是否可达',
      '替代老旧的 telnet 客户端检测端口连通性',
    ],
    syntax: 'Test-NetConnection -ComputerName <host> [-Port <port> | -DiagnoseRouting] [-InformationLevel Detailed]',
    params: [
      { flag: '-ComputerName', description: '目标主机名或 IP 地址' },
      { flag: '-Port', description: '目标 TCP 端口号 (1~65535)，不能与 -DiagnoseRouting 同时使用' },
      { flag: '-DiagnoseRouting', description: '仅输出路由诊断与源地址选择信息（与 -Port 互斥）' },
      { flag: '-InformationLevel Detailed', description: '输出详细网卡、源 IP (SourceAddress) 与下一跳路由信息' },
    ],
    examples: [
      { cmd: 'Test-NetConnection -ComputerName 223.5.5.5 -Port 53 -InformationLevel Detailed', note: '同时查看端口连通性、源 IP 与下一跳网关' },
      { cmd: 'Test-NetConnection -ComputerName 10.6.104.64 -DiagnoseRouting', note: '单独诊断访问目标 IP 的路由选路决策' },
    ],
    outputGuide: [
      'TcpTestSucceeded : True 表示 TCP 三次握手成功，目标服务监听正常且路径放行。',
      'TcpTestSucceeded : False 表示端口未监听、中间安全组阻断或目标防火墙丢包。',
    ],
    commonErrors: [
      { error: 'WARNING: TCP connect to (... : port) failed', cause: '目标端口拒绝连接或被防火墙/安全组丢弃数据包。' },
    ],
    quickPreset: {
      tool: 'test_net_connection',
      target: '223.5.5.5',
      port: 53,
      diagnose_routing: false,
    },
    quiz: [
      {
        question: '在现代 Windows 10/11 中，不额外安装 telnet 客户端也能测试目标 5432 端口是否连通的命令是？',
        options: [
          'ping -p 5432',
          'Test-NetConnection -ComputerName <ip> -Port 5432',
          'ipconfig /port 5432',
          'arp -p 5432',
        ],
        answerIndex: 1,
        explanation: 'PowerShell 内置的 Test-NetConnection 支持 -Port 参数直接发起 TCP 三次握手探测。',
      },
    ],
  },
  {
    id: 'get_net_tcp_connection',
    name: 'Get-NetTCPConnection',
    category: 'PowerShell',
    summary: 'PowerShell 结构化查询本机 TCP 连接状态表，支持按连接状态（Listen/Established）和本地端口精确过滤。',
    scenarios: [
      '快速过滤出本机所有正在监听 (Listen) 的 TCP 端口',
      '按本地端口号直接定位 OwningProcess PID',
    ],
    syntax: 'Get-NetTCPConnection [-State <State>] [-LocalPort <Port>]',
    params: [
      { flag: '-State', description: '过滤连接状态，如 Listen、Established、TimeWait' },
      { flag: '-LocalPort', description: '过滤本地端口号' },
    ],
    examples: [
      { cmd: 'Get-NetTCPConnection -State Listen', note: '列出本机所有正在监听的 TCP 端口' },
    ],
    outputGuide: [
      'OwningProcess 字段即为占用该连接的进程 PID。',
      'LocalAddress 为 :: 表示同时监听 IPv6（通常双栈下也会接受 IPv4 映射连接）。',
    ],
    commonErrors: [],
    quickPreset: {
      tool: 'get_net_tcp_connection',
      state_filter: 'Listen',
      local_port: null,
    },
    quiz: [
      {
        question: '使用 Get-NetTCPConnection 只筛选本机正在监听的端口，应传递哪个参数值？',
        options: ['-State Open', '-State Listen', '-Mode Server', '-Type Bind'],
        answerIndex: 1,
        explanation: 'PowerShell Get-NetTCPConnection 使用 -State Listen 筛选监听套接字。',
      },
    ],
  },
  {
    id: 'get_net_ip_configuration',
    name: 'Get-NetIPConfiguration',
    category: 'PowerShell',
    summary: 'PowerShell 获取本机各网络接口的详细 IP 配置、网关、DNS 服务器及接口连接配置文件。',
    scenarios: [
      '比 ipconfig 更清晰地查看每个接口的 IPv4/IPv6、DNS 与网络配置文件 (NetworkCategory)',
    ],
    syntax: 'Get-NetIPConfiguration -Detailed',
    params: [{ flag: '-Detailed', description: '包含连接配置文件 (Public/Private) 与详细网关/DNS 信息' }],
    examples: [{ cmd: 'Get-NetIPConfiguration -Detailed', note: '输出所有网卡的详细 IP 与网络分类' }],
    outputGuide: [
      'NetProfile.NetworkCategory（公用/专用）会直接决定 Windows 防火墙启用哪一套入站规则！',
    ],
    commonErrors: [],
    quickPreset: {
      tool: 'get_net_ip_configuration',
    },
    quiz: [
      {
        question: 'Windows 中网卡的 NetworkCategory (公用/专用) 主要影响什么？',
        options: [
          '网卡最大传输速率',
          'Windows Defender 防火墙所应用的入站规则集',
          'MAC 地址格式',
          'ARP 缓存老化时间',
        ],
        answerIndex: 1,
        explanation: 'Windows 防火墙分别针对“专用网络”和“公用网络”应用不同严格程度的入站拦截策略。',
      },
    ],
  },
]
