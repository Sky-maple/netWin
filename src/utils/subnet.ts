export interface SubnetAnalysis {
  inputIp: string
  prefix: number
  subnetMask: string
  wildcardMask: string
  networkAddress: string
  broadcastAddress: string
  firstHost: string
  lastHost: string
  totalAddresses: number
  usableHosts: number
  ipClass: string
  scopeLabel: string
  ipBinary: string
  maskBinary: string
  networkBinary: string
  ipHex: string
}

export interface SubnetSplitItem {
  index: number
  cidr: string
  networkAddress: string
  firstHost: string
  lastHost: string
  broadcastAddress: string
  usableHosts: number
  subnetMask: string
}

export function parseIpv4ToInt(ip: string): number | null {
  const parts = ip.trim().split('.')
  if (parts.length !== 4) return null
  let acc = 0
  for (const part of parts) {
    if (!/^\d+$/.test(part)) return null
    const n = Number(part)
    if (n < 0 || n > 255) return null
    acc = (acc << 8) | n
  }
  return acc >>> 0
}

export function intToIpv4(num: number): string {
  const u = num >>> 0
  return [(u >>> 24) & 255, (u >>> 16) & 255, (u >>> 8) & 255, u & 255].join('.')
}

export function intToBinaryOctets(num: number): string {
  const u = num >>> 0
  return [24, 16, 8, 0]
    .map((shift) => ((u >>> shift) & 255).toString(2).padStart(8, '0'))
    .join('.')
}

export function maskToPrefix(mask: string): number | null {
  const n = parseIpv4ToInt(mask)
  if (n === null) return null
  // 必须是连续 1 后接连续 0
  const inv = (~n) >>> 0
  if ((inv & (inv + 1)) !== 0) return null
  let prefix = 0
  let cur = n
  while ((cur & 0x80000000) !== 0) {
    prefix++
    cur = (cur << 1) >>> 0
  }
  return prefix
}

export function prefixToMaskInt(prefix: number): number {
  if (prefix <= 0) return 0
  if (prefix >= 32) return 0xffffffff >>> 0
  return (0xffffffff << (32 - prefix)) >>> 0
}

function classifyIpv4(ipInt: number): { ipClass: string; scopeLabel: string } {
  const first = (ipInt >>> 24) & 255
  const second = (ipInt >>> 16) & 255

  let ipClass = 'A 类'
  if (first >= 128 && first <= 191) ipClass = 'B 类'
  else if (first >= 192 && first <= 223) ipClass = 'C 类'
  else if (first >= 224 && first <= 239) ipClass = 'D 类 (组播)'
  else if (first >= 240) ipClass = 'E 类 (保留)'

  let scopeLabel = '公网 IP (Public)'
  if (first === 10) {
    scopeLabel = '私网地址 (RFC 1918: 10.0.0.0/8)'
  } else if (first === 172 && second >= 16 && second <= 31) {
    scopeLabel = '私网地址 (RFC 1918: 172.16.0.0/12)'
  } else if (first === 192 && second === 168) {
    scopeLabel = '私网地址 (RFC 1918: 192.168.0.0/16)'
  } else if (first === 127) {
    scopeLabel = '本地回环地址 (Loopback 127.0.0.0/8)'
  } else if (first === 169 && second === 254) {
    scopeLabel = '链路本地 / APIPA (169.254.0.0/16)'
  } else if (first === 100 && second >= 64 && second <= 127) {
    scopeLabel = '运营商级 NAT (CGNAT 100.64.0.0/10)'
  } else if (first >= 224 && first <= 239) {
    scopeLabel = '组播地址 (Multicast)'
  }

  return { ipClass, scopeLabel }
}

export function analyzeSubnet(ipStr: string, prefix: number): SubnetAnalysis | null {
  if (!Number.isInteger(prefix) || prefix < 0 || prefix > 32) return null
  const ipInt = parseIpv4ToInt(ipStr)
  if (ipInt === null) return null

  const maskInt = prefixToMaskInt(prefix)
  const wildcardInt = (~maskInt) >>> 0
  const networkInt = (ipInt & maskInt) >>> 0
  const broadcastInt = (networkInt | wildcardInt) >>> 0

  const totalAddresses = Math.pow(2, 32 - prefix)
  let usableHosts = 0
  let firstHost = intToIpv4(networkInt)
  let lastHost = intToIpv4(broadcastInt)

  if (prefix === 32) {
    usableHosts = 1
  } else if (prefix === 31) {
    usableHosts = 2
  } else {
    usableHosts = Math.max(0, totalAddresses - 2)
    firstHost = intToIpv4((networkInt + 1) >>> 0)
    lastHost = intToIpv4((broadcastInt - 1) >>> 0)
  }

  const { ipClass, scopeLabel } = classifyIpv4(ipInt)

  return {
    inputIp: intToIpv4(ipInt),
    prefix,
    subnetMask: intToIpv4(maskInt),
    wildcardMask: intToIpv4(wildcardInt),
    networkAddress: intToIpv4(networkInt),
    broadcastAddress: intToIpv4(broadcastInt),
    firstHost,
    lastHost,
    totalAddresses,
    usableHosts,
    ipClass,
    scopeLabel,
    ipBinary: intToBinaryOctets(ipInt),
    maskBinary: intToBinaryOctets(maskInt),
    networkBinary: intToBinaryOctets(networkInt),
    ipHex: '0x' + ipInt.toString(16).toUpperCase().padStart(8, '0'),
  }
}

export function splitSubnets(
  ipStr: string,
  basePrefix: number,
  targetPrefix: number,
  maxItems = 64
): SubnetSplitItem[] {
  const base = analyzeSubnet(ipStr, basePrefix)
  if (!base || targetPrefix < basePrefix || targetPrefix > 32) return []
  const baseNetInt = parseIpv4ToInt(base.networkAddress)!
  const count = Math.pow(2, targetPrefix - basePrefix)
  const blockSize = Math.pow(2, 32 - targetPrefix)
  const items: SubnetSplitItem[] = []
  const limit = Math.min(count, maxItems)

  for (let i = 0; i < limit; i++) {
    const netInt = (baseNetInt + i * blockSize) >>> 0
    const sub = analyzeSubnet(intToIpv4(netInt), targetPrefix)
    if (!sub) break
    items.push({
      index: i + 1,
      cidr: `${sub.networkAddress}/${targetPrefix}`,
      networkAddress: sub.networkAddress,
      firstHost: sub.firstHost,
      lastHost: sub.lastHost,
      broadcastAddress: sub.broadcastAddress,
      usableHosts: sub.usableHosts,
      subnetMask: sub.subnetMask,
    })
  }
  return items
}
