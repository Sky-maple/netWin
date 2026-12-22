export interface LessonItem {
  id: string
  title: string
  durationMin: number
  summary: string
  keyPoints: string[]
  practiceTip: string
  relatedRoute?: string
}

export interface CurriculumStage {
  id: string
  stageTitle: string
  subtitle: string
  lessons: LessonItem[]
}

export const CURRICULUM_STAGES: CurriculumStage[] = [
  {
    id: 'stage-1',
    stageTitle: '第一阶段：网络基础',
    subtitle: '掌握 IP、MAC、子网掩码、网关、DNS 与 DHCP 核心概念',
    lessons: [
      {
        id: 's1-what-is-net',
        title: '1.1 网络是什么与通信模型',
        durationMin: 10,
        summary: '理解计算机网络中主机、链路、交换与寻址的基本职责，建立端到端数据包流转视角。',
        keyPoints: [
          '端系统通过网络接口卡 (NIC) 接入链路，所有业务最终都被切分为数据包进行发送。',
          '局域网通信依赖二层 MAC 寻址，跨网段通信依赖三层 IP 寻址与路由器转发。',
        ],
        practiceTip: '在「网络信息中心」查看本机活动网卡与默认网关，确认数据包的第一出口。',
        relatedRoute: '/network-info',
      },
      {
        id: 's1-lan-wan',
        title: '1.2 局域网 (LAN) 与广域网 (WAN)',
        durationMin: 10,
        summary: '区分内网广播域与公网互联边界，理解 NAT 在家庭与企业接入中的作用。',
        keyPoints: [
          'LAN 覆盖园区/家庭范围，延迟低（通常 < 1ms~5ms），以交换机为核心。',
          'WAN 连接不同地域自治系统，通过运营商路由与光传输网互联。',
        ],
        practiceTip: '对比 Ping 默认网关（LAN）与 Ping 223.5.5.5（WAN）的 RTT 延迟差异。',
        relatedRoute: '/diagnostics',
      },
      {
        id: 's1-ip-addr',
        title: '1.3 IP 地址与公私网划分',
        durationMin: 15,
        summary: '掌握 IPv4 点分十进制结构、IPv6 基础表示，以及 RFC 1918 私网地址段。',
        keyPoints: [
          '私网三段：10.0.0.0/8、172.16.0.0/12、192.168.0.0/16，不可直接在公网路由。',
          '特殊地址：127.0.0.1（本地回环）、169.254.x.x（DHCP 失败备用地址 APIPA）。',
        ],
        practiceTip: '打开「子网与实验」输入本机 IP，观察其二进制与网络分类归属。',
        relatedRoute: '/subnet-lab',
      },
      {
        id: 's1-mac-addr',
        title: '1.4 MAC 地址与二层标识',
        durationMin: 10,
        summary: '理解 48 位物理地址的 OUI 厂商前缀与二层以太网帧封装机制。',
        keyPoints: [
          'MAC 地址仅在当前广播域/网段内有效，每经过一台路由器源/目的 MAC 都会重写，而源/目的 IP 保持不变。',
        ],
        practiceTip: '在「网络信息中心」查看本机物理网卡 MAC 与 ARP 缓存中的网关 MAC。',
        relatedRoute: '/network-info',
      },
      {
        id: 's1-subnet-mask',
        title: '1.5 子网掩码与 CIDR',
        durationMin: 20,
        summary: '掌握通过“IP 与掩码按位与”计算网络号，以及 CIDR /24、/16 等斜杠记法。',
        keyPoints: [
          '掩码决定了 IP 中哪一部分是网络位、哪一部分是主机位。',
          '判断两台主机是否同网段：分别与各自子网掩码做按位 AND，结果一致才可直接二层通信。',
        ],
        practiceTip: '使用「子网与实验」练习 /24 拆分为 4 个 /26 子网。',
        relatedRoute: '/subnet-lab',
      },
      {
        id: 's1-gateway',
        title: '1.6 默认网关的作用',
        durationMin: 12,
        summary: '理解当目标 IP 不在本地子网时，操作系统如何将数据包交给默认网关转发。',
        keyPoints: [
          '没有配置默认网关的主机仍可访问同网段主机，但无法访问外网或跨网段服务器。',
        ],
        practiceTip: '在诊断中心运行 route print -4，观察 0.0.0.0 默认路由指向。',
        relatedRoute: '/diagnostics',
      },
      {
        id: 's1-dns',
        title: '1.7 DNS 域名系统',
        durationMin: 15,
        summary: '理解域名到 IP 的分层解析体系与本地 Hosts / DNS 缓存优先级。',
        keyPoints: [
          '浏览器解析顺序：浏览器缓存 -> 系统 Hosts 与 DNS 缓存 -> 递归 DNS 服务器。',
        ],
        practiceTip: '用 nslookup 对比本机默认 DNS 与 223.5.5.5 的解析结果。',
        relatedRoute: '/diagnostics',
      },
      {
        id: 's1-dhcp',
        title: '1.8 DHCP 动态地址分配 (DORA)',
        durationMin: 12,
        summary: '掌握 Discover -> Offer -> Request -> Acknowledge 四步广播租约协商流程。',
        keyPoints: [
          'DHCP 不仅下发 IP 和掩码，还同时下发默认网关、DNS 服务器与租约有效期。',
        ],
        practiceTip: '在诊断中心运行 ipconfig /all 查看本机网卡 DHCP 租约信息。',
        relatedRoute: '/diagnostics',
      },
    ],
  },
  {
    id: 'stage-2',
    stageTitle: '第二阶段：网络协议',
    subtitle: '深入理解 OSI/TCP-IP 分层、ARP、ICMP、TCP/UDP 与 HTTP/HTTPS',
    lessons: [
      {
        id: 's2-osi-tcpip',
        title: '2.1 OSI 七层与 TCP/IP 四层模型',
        durationMin: 15,
        summary: '对应每一层的封装单元（帧/包/段）与排查问题时的“自下而上 / 分层定位法”。',
        keyPoints: [
          '链路层看网线/MAC/ARP，网络层看 IP/路由/Ping，传输层看端口/TCP 握手，应用层看 DNS/HTTP。',
        ],
        practiceTip: '排查断网时养成“先链路 -> 再网关 -> 再公网 IP -> 再 DNS -> 再端口”习惯。',
      },
      {
        id: 's2-arp-icmp',
        title: '2.2 ARP 与 ICMP 协议原理',
        durationMin: 15,
        summary: '分析 ARP 广播请求与单播响应，以及 ICMP Echo / TTL Exceeded 在诊断中的机制。',
        keyPoints: [
          'Ping 使用 ICMP Type 8 (Request) 和 Type 0 (Reply)；Tracert 利用 Type 11 (Time Exceeded)。',
        ],
        practiceTip: '在「网络信息中心 -> ARP 缓存」观察本机动态学习到的邻居 MAC。',
        relatedRoute: '/network-info',
      },
      {
        id: 's2-tcp-udp',
        title: '2.3 TCP 三次握手、四次挥手与 UDP',
        durationMin: 20,
        summary: '理解 SYN / SYN-ACK / ACK 建立连接过程、TIME_WAIT 状态意义及 UDP 无连接特点。',
        keyPoints: [
          'TCP 提供可靠字节流、拥塞控制与重传；UDP 低开销，适合 DNS、音视频、QUIC。',
          '大量 CLOSE_WAIT 往往意味着应用程序代码未正确关闭 socket。',
        ],
        practiceTip: '打开「子网与实验」查看 TCP 握手/挥手交互动画，并在「连接监控」观察真实状态。',
        relatedRoute: '/monitor',
      },
      {
        id: 's2-http-dns',
        title: '2.4 HTTP/HTTPS 与 DNS 解析全过程',
        durationMin: 15,
        summary: '串起一次网页请求背后的 DNS 递归查询、TCP 握手、TLS 握手与 HTTP 报文交互。',
        keyPoints: [
          'HTTPS 在 TCP 之上叠加 TLS 1.2/1.3 加密隧道，默认端口 443。',
        ],
        practiceTip: '用 Test-NetConnection 测试公网站点 443 端口握手耗时。',
        relatedRoute: '/diagnostics',
      },
    ],
  },
  {
    id: 'stage-3',
    stageTitle: '第三阶段：网络工程',
    subtitle: '交换机、路由器、VLAN、静态/动态路由、NAT、ACL 与 VPN',
    lessons: [
      {
        id: 's3-switch-router',
        title: '3.1 交换机、路由器与 VLAN 隔离',
        durationMin: 18,
        summary: '理解 CAM MAC 转发表、802.1Q VLAN Tag (Access/Trunk) 与跨 VLAN 路由。',
        keyPoints: [
          '交换机隔离冲突域但默认在同一广播域；VLAN 将单台交换机逻辑拆分为多个广播域。',
        ],
        practiceTip: '在「网络信息中心 -> ARP 缓存」理解同一广播域内的二层通信边界。',
        relatedRoute: '/network-info',
      },
      {
        id: 's3-routing-nat',
        title: '3.2 静态路由、动态路由基础与 NAT',
        durationMin: 18,
        summary: '理解最长前缀匹配、OSPF/BGP 定位，以及 SNAT/DNAT 端口映射原理。',
        keyPoints: [
          'SNAT 解决内网上公网问题；DNAT（端口转发）把公网端口流量引入内网服务器。',
        ],
        practiceTip: '在「网络信息中心 -> 路由表」检视本机路由优先级 (Metric)。',
        relatedRoute: '/network-info',
      },
      {
        id: 's3-acl-vpn',
        title: '3.3 ACL 访问控制与 VPN 隧道',
        durationMin: 15,
        summary: '理解五元组包过滤规则与 IPSec / WireGuard / SSL VPN 对路由表与加密的影响。',
        keyPoints: [
          '开启全局 VPN 后常会新增一条高优先级默认路由或虚拟网卡路由。',
        ],
        practiceTip: '在「故障排查中心」演练“案例五：路由配置错误”的多网卡与 VPN 选路排查。',
        relatedRoute: '/troubleshoot',
      },
    ],
  },
  {
    id: 'stage-4',
    stageTitle: '第四阶段：Windows 网络实战',
    subtitle: '网卡、路由、端口监听、连通性、DNS 排障与防火墙实战',
    lessons: [
      {
        id: 's4-win-net',
        title: '4.1 Windows 网卡、IP 与路由实战',
        durationMin: 15,
        summary: '使用 ipconfig、Get-NetIPConfiguration 与 route print 定位多网卡跃点冲突。',
        keyPoints: [
          '同时连接有线与 Wi-Fi 或安装虚拟机虚拟网卡时，容易出现路由跃点数异常。',
        ],
        practiceTip: '在「网络诊断中心」依次执行 Get-NetIPConfiguration 与 route print -4 对比结果。',
        relatedRoute: '/diagnostics',
      },
      {
        id: 's4-win-port-fw',
        title: '4.2 端口监听、连通性与 Windows 防火墙',
        durationMin: 18,
        summary: '结合 netstat -ano、Get-NetTCPConnection 与 Test-NetConnection 排查端口拒绝。',
        keyPoints: [
          '能 Ping 通但端口不通，常见两大元凶：服务只监听在 127.0.0.1，或被防火墙入站规则拦截。',
        ],
        practiceTip: '在「故障排查中心」实操案例二与案例六，定位端口拦截问题。',
        relatedRoute: '/troubleshoot',
      },
    ],
  },
  {
    id: 'stage-5',
    stageTitle: '第五阶段：网络安全基础',
    subtitle: '端口暴露面分析、连接异常识别、防火墙加固与常见攻击原理',
    lessons: [
      {
        id: 's5-security',
        title: '5.1 端口暴露面、TCP 连接异常与安全加固',
        durationMin: 20,
        summary: '理解 SYN Flood、ARP 欺骗、端口扫描原理及最小暴露面安全基线。',
        keyPoints: [
          '定期通过「连接监控」审计非预期 LISTENING 端口与未知外连进程 PID。',
          '数据库（5432/3306）及管理端口严禁无限制对公网 0.0.0.0 开放。',
        ],
        practiceTip: '打开「网络连接监控」检查本机当前处于 LISTEN 与 ESTABLISHED 的所有进程。',
        relatedRoute: '/monitor',
      },
    ],
  },
]
