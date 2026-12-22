import type { DiagnosticRequest } from '@/types/diagnostics'

export interface TroubleshootStep {
  stepTitle: string
  instruction: string
  presetRequest: DiagnosticRequest
  expectedObservation: string
  conclusionHint: string
}

export interface TroubleshootCase {
  id: string
  title: string
  severity: '常见' | '高频' | '企业实战'
  symptom: string
  rootCauseSummary: string
  steps: TroubleshootStep[]
}

export const TROUBLESHOOT_CASES: TroubleshootCase[] = [
  {
    id: 'case-1-unreachable',
    title: '案例一：本机无法连接服务器',
    severity: '常见',
    symptom: '业务系统提示“无法访问此网站”或“连接超时”，需要从本机网卡、网关到目标路径逐层定位断点。',
    rootCauseSummary: '常见原因包括本机未获取有效 IP/网关、默认路由错误、目标主机不可达或中间链路中断。',
    steps: [
      {
        stepTitle: '第 1 步：核对本机 IP、子网掩码与默认网关',
        instruction: '执行 ipconfig /all 检查当前活动网卡是否获取到正确 IP，确认未出现 169.254.x.x 且默认网关存在。',
        presetRequest: { tool: 'ipconfig', mode: 'all', confirmed: false },
        expectedObservation: '活动网卡存在合法 IPv4 与默认网关，DNS 服务器地址非空。',
        conclusionHint: '若无默认网关或 IP 为 169.254.x.x，问题在本机 DHCP/物理链路，无需继续测公网。',
      },
      {
        stepTitle: '第 2 步：测试三层连通性与延迟',
        instruction: '向公网参考节点（或目标服务器 IP）发起 ICMP Ping 检测基础连通性。',
        presetRequest: {
          tool: 'ping',
          target: '223.5.5.5',
          count: 4,
          timeout_ms: 2000,
          ipv4_only: true,
          ipv6_only: false,
        },
        expectedObservation: '收到回复且丢包率为 0%。',
        conclusionHint: '若网关可通但公网全超时，需排查上联路由 NAT 或代理配置。',
      },
      {
        stepTitle: '第 3 步：追踪跨网段路由路径定位断点',
        instruction: '执行 tracert -d 观察数据包在第几跳中断。',
        presetRequest: {
          tool: 'tracert',
          target: '223.5.5.5',
          max_hops: 15,
          resolve_names: false,
          timeout_ms: 2000,
        },
        expectedObservation: '第 1 跳到达默认网关，随后逐跳推进至目标。',
        conclusionHint: '哪一跳之后连续超时不再恢复，通常即定位到该跳设备或其下游链路故障。',
      },
    ],
  },
  {
    id: 'case-2-ping-ok-port-fail',
    title: '案例二：IP 可以 Ping 通，但端口无法连接',
    severity: '高频',
    symptom: 'Ping 目标服务器 IP 延迟正常且 0% 丢包，但浏览器/客户端访问指定端口（如 8080/443）失败。',
    rootCauseSummary: 'ICMP 通仅证明三层 IP 可达，不代表传输层服务在监听或端口未被防火墙/安全组拦截。',
    steps: [
      {
        stepTitle: '第 1 步：验证三层连通基线',
        instruction: '确认本机到目标节点（示例 223.5.5.5）三层 ICMP 连通正常。',
        presetRequest: {
          tool: 'ping',
          target: '223.5.5.5',
          count: 3,
          timeout_ms: 2000,
          ipv4_only: true,
          ipv6_only: false,
        },
        expectedObservation: 'Ping 正常返回。',
        conclusionHint: '排除路由与物理链路断连问题，聚焦传输层端口。',
      },
      {
        stepTitle: '第 2 步：执行 TCP 三次握手端口探测',
        instruction: '使用 PowerShell Test-NetConnection 直接对目标端口发起 TCP 握手测试。',
        presetRequest: {
          tool: 'test_net_connection',
          target: '223.5.5.5',
          port: 53,
          diagnose_routing: false,
        },
        expectedObservation: '观察 TcpTestSucceeded 字段为 True 还是 False。',
        conclusionHint: '若为 False，请登录目标主机检查服务是否监听 0.0.0.0 而非 127.0.0.1，以及防火墙放行规则。',
      },
      {
        stepTitle: '第 3 步：核查本机侧监听与绑定状态',
        instruction: '若测试本机服务，使用 netstat -ano 检查目标端口是否处于 LISTENING。',
        presetRequest: { tool: 'netstat', proto: 'tcp', show_pid: true, numeric: true },
        expectedObservation: '可见对应端口处于 LISTENING 且绑定地址包含 0.0.0.0 或具体网卡 IP。',
        conclusionHint: '若仅绑定 127.0.0.1，则局域网外部设备必然连接失败。',
      },
    ],
  },
  {
    id: 'case-3-dns-fail',
    title: '案例三：域名无法解析',
    severity: '高频',
    symptom: '直接 Ping 服务器 IP 可以通，但通过域名访问提示找不到主机或网页报错 DNS_PROBE_FINISHED。',
    rootCauseSummary: '本机 DNS 服务器配置失效、VPN/代理篡改 DNS、或本机 DNS 缓存过期污染。',
    steps: [
      {
        stepTitle: '第 1 步：检查网卡当前生效的 DNS 服务器',
        instruction: '查看 Get-NetIPConfiguration 获取各接口实际使用的 DNS 服务器列表。',
        presetRequest: { tool: 'get_net_ip_configuration' },
        expectedObservation: '确认主用网卡 DNSServer 字段指向可达的 DNS 地址。',
        conclusionHint: '若出现失效的旧内网 DNS IP 或无效隧道地址，会导致全部域名超时。',
      },
      {
        stepTitle: '第 2 步：对比指定公共 DNS 的解析结果',
        instruction: '使用 nslookup 指定向 223.5.5.5 查询域名 A 记录，验证域名本身是否正常。',
        presetRequest: {
          tool: 'nslookup',
          domain: 'www.baidu.com',
          dns_server: '223.5.5.5',
          record_type: 'A',
        },
        expectedObservation: '能够正常返回解析出的 IP 地址列表。',
        conclusionHint: '若公共 DNS 正常而默认 DNS 失败，说明本机 DNS 服务器配置或局域网 DNS 转发异常。',
      },
      {
        stepTitle: '第 3 步：测试 DNS 服务器 TCP/53 连通性',
        instruction: '验证本机与 DNS 服务器的 53 端口是否被防火墙拦截。',
        presetRequest: {
          tool: 'test_net_connection',
          target: '223.5.5.5',
          port: 53,
          diagnose_routing: false,
        },
        expectedObservation: 'TcpTestSucceeded 为 True。',
        conclusionHint: '必要时可在诊断中心执行 ipconfig /flushdns 刷新本地 DNS 缓存。',
      },
    ],
  },
  {
    id: 'case-4-cross-subnet',
    title: '案例四：跨网段通信失败',
    severity: '企业实战',
    symptom: '同网段设备互访正常，但访问另一子网（如 10.20.0.0/24）服务器失败。',
    rootCauseSummary: '子网掩码配置错位导致误判为同网段（发 ARP 而非走网关），或网关缺少回程路由。',
    steps: [
      {
        stepTitle: '第 1 步：核对本机 IP 与掩码，验证是否同网段',
        instruction: '运行 ipconfig /all 检查本机掩码位数，并结合「子网计算器」判断目标是否在本地子网内。',
        presetRequest: { tool: 'ipconfig', mode: 'all', confirmed: false },
        expectedObservation: '确认掩码无误且配置了正确的默认网关。',
        conclusionHint: '掩码配得过大（如把 /24 配成 /16）会让主机误以为跨网段目标就在本地而直接发 ARP！',
      },
      {
        stepTitle: '第 2 步：检查 ARP 表确认网关解析正常',
        instruction: '运行 arp -a 确认默认网关 IP 已解析出合法的 MAC 地址。',
        presetRequest: { tool: 'arp', mode: 'list_all' },
        expectedObservation: '网关 IP 对应存在 Dynamic MAC 记录。',
        conclusionHint: '若网关都无 ARP 映射，先排查二层交换机 VLAN 与网线连接。',
      },
      {
        stepTitle: '第 3 步：检查本机路由表出口',
        instruction: '运行 route print -4 确认目标网段走的是哪张网卡和网关。',
        presetRequest: { tool: 'route', mode: 'print_ipv4' },
        expectedObservation: '存在指向正确网关的默认路由或特定静态路由。',
        conclusionHint: '确认流量没有误入断开的虚拟网卡或 VPN 接口。',
      },
    ],
  },
  {
    id: 'case-5-route-error',
    title: '案例五：路由配置错误（多网卡 / VPN 冲突）',
    severity: '企业实战',
    symptom: '插入双网卡、开启虚拟机或连接企业 VPN 后，原本正常的公网或内网服务突然不可达。',
    rootCauseSummary: '存在多条默认路由 (0.0.0.0/0) 或静态路由跃点数 (Metric) 抢占导致数据包走错出口网卡。',
    steps: [
      {
        stepTitle: '第 1 步：审查 IPv4 路由表中的 0.0.0.0 路由与 Metric',
        instruction: '执行 route print -4，重点查看网络目标为 0.0.0.0 的所有条目及其跃点数。',
        presetRequest: { tool: 'route', mode: 'print_ipv4' },
        expectedObservation: '识别哪个网关与接口的跃点数最小（优先级最高）。',
        conclusionHint: '跃点数最小的那条默认路由决定了本机的实际公网出口。',
      },
      {
        stepTitle: '第 2 步：使用 Test-NetConnection 诊断实际选路',
        instruction: '添加 -DiagnoseRouting 查看 Windows 实际选中的源 IP 与下一跳网关。',
        presetRequest: {
          tool: 'test_net_connection',
          target: '223.5.5.5',
          port: null,
          diagnose_routing: true,
        },
        expectedObservation: '输出 SelectedSourceAddress 与 NextHop 字段。',
        conclusionHint: '若 SelectedSourceAddress 不是你的主网卡 IP，即说明选路发生错配。',
      },
    ],
  },
  {
    id: 'case-6-firewall',
    title: '案例六：Windows 防火墙拦截连接',
    severity: '高频',
    symptom: '本地服务已启动且在端口监听，本机访问 localhost 正常，但局域网同事连接始终超时。',
    rootCauseSummary: '当前网卡处于“公用网络 (Public)”配置，Windows Defender 防火墙拦截了未放行的入站端口。',
    steps: [
      {
        stepTitle: '第 1 步：检查网卡的网络配置文件分类',
        instruction: '执行 Get-NetIPConfiguration -Detailed 查看 NetProfile.NetworkCategory。',
        presetRequest: { tool: 'get_net_ip_configuration' },
        expectedObservation: '查看接口是 Public（公用）还是 Private（专用）。',
        conclusionHint: 'Windows 在 Public 配置文件下默认拦截绝大多数入站连接。',
      },
      {
        stepTitle: '第 2 步：确认端口监听地址非仅限 127.0.0.1',
        instruction: '执行 Get-NetTCPConnection -State Listen 检查监听的 LocalAddress。',
        presetRequest: { tool: 'get_net_tcp_connection', state_filter: 'Listen', local_port: null },
        expectedObservation: '目标端口应绑定在 0.0.0.0 或 ::，而非仅 127.0.0.1。',
        conclusionHint: '确认监听地址无误后，需在 Windows 防火墙高级安全设置中放行对应入站端口。',
      },
    ],
  },
  {
    id: 'case-7-postgres-5432',
    title: '案例七：数据库 5432 端口无法访问',
    severity: '企业实战',
    symptom: '应用服务连接 PostgreSQL 5432 端口报 Connection refused 或 Timeout。',
    rootCauseSummary: 'PostgreSQL 服务未监听外网网卡 (`listen_addresses`)、`pg_hba.conf` 未放行来源网段，或 5432 端口被防火墙拦截。',
    steps: [
      {
        stepTitle: '第 1 步：检查本机是否有进程在 5432 端口监听',
        instruction: '执行 Get-NetTCPConnection 筛选 LocalPort = 5432，查看监听状态与绑定 IP。',
        presetRequest: { tool: 'get_net_tcp_connection', state_filter: null, local_port: 5432 },
        expectedObservation: '若本机安装了 PostgreSQL，应看到 Listen 状态条目及所属 PID。',
        conclusionHint: '若 LocalAddress 仅为 127.0.0.1，需修改 postgresql.conf 中 listen_addresses = \'*\' 并重启服务。',
      },
      {
        stepTitle: '第 2 步：测试到目标主机 5432 端口的 TCP 握手',
        instruction: '使用 Test-NetConnection 对 127.0.0.1（或目标数据库 IP）的 5432 端口发起连接测试。',
        presetRequest: {
          tool: 'test_net_connection',
          target: '127.0.0.1',
          port: 5432,
          diagnose_routing: false,
        },
        expectedObservation: 'TcpTestSucceeded 为 True 代表网络层与防火墙已放通该端口。',
        conclusionHint: '若 TCP 握手成功但数据库仍拒绝认证，请排查 pg_hba.conf 白名单规则。',
      },
    ],
  },
  {
    id: 'case-8-nginx-proxy',
    title: '案例八：Nginx 反向代理连接失败 (502 Bad Gateway)',
    severity: '企业实战',
    symptom: '前端访问 Nginx 80/443 端口返回 502 Bad Gateway 或连接上游服务超时。',
    rootCauseSummary: 'Nginx 成功收到请求但连接 `proxy_pass` 后端端口失败（后端进程未启动、端口写错、或本地回环 IPv6/IPv4 绑定不一致）。',
    steps: [
      {
        stepTitle: '第 1 步：检查 Nginx 与上游应用端口监听情况',
        instruction: '运行 netstat -ano -p TCP 查看 80/443 及上游应用端口（如 8080/3000）是否都在 LISTENING。',
        presetRequest: { tool: 'netstat', proto: 'tcp', show_pid: true, numeric: true },
        expectedObservation: '上游应用端口存在于列表中，注意区分它绑定的是 127.0.0.1 还是 ::1。',
        conclusionHint: '若后端只监听 IPv4 127.0.0.1，而 Nginx proxy_pass 写了 localhost 解析为 ::1，就会触发 502！',
      },
      {
        stepTitle: '第 2 步：验证后端目标端口连通性',
        instruction: '使用 Test-NetConnection 测试上游端口是否可完成 TCP 握手。',
        presetRequest: {
          tool: 'test_net_connection',
          target: '127.0.0.1',
          port: 80,
          diagnose_routing: false,
        },
        expectedObservation: '确认相应端口 TcpTestSucceeded 状态。',
        conclusionHint: '确保 Nginx proxy_pass 使用明确可达的 IP（如 127.0.0.1）并与后端监听栈一致。',
      },
    ],
  },
]
