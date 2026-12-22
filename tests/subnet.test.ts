import assert from 'node:assert/strict'
import { analyzeSubnet, maskToPrefix, splitSubnets } from '../src/utils/subnet.ts'

// 1. 基本 /24 分析
const res24 = analyzeSubnet('192.168.10.25', 24)
assert.ok(res24)
assert.equal(res24.networkAddress, '192.168.10.0')
assert.equal(res24.broadcastAddress, '192.168.10.255')
assert.equal(res24.firstHost, '192.168.10.1')
assert.equal(res24.lastHost, '192.168.10.254')
assert.equal(res24.usableHosts, 254)
assert.equal(res24.subnetMask, '255.255.255.0')
assert.equal(res24.wildcardMask, '0.0.0.255')

// 2. /26 题目校验
const res26 = analyzeSubnet('192.168.20.77', 26)
assert.ok(res26)
assert.equal(res26.networkAddress, '192.168.20.64')
assert.equal(res26.broadcastAddress, '192.168.20.127')
assert.equal(res26.usableHosts, 62)

// 3. 子网掩码反推前缀
assert.equal(maskToPrefix('255.255.252.0'), 22)
assert.equal(maskToPrefix('255.255.0.1'), null)

// 4. 子网拆分
const splits = splitSubnets('192.168.1.0', 24, 26)
assert.equal(splits.length, 4)
assert.equal(splits[1].cidr, '192.168.1.64/26')
assert.equal(splits[3].broadcastAddress, '192.168.1.255')

console.log('All subnet engine unit tests passed!')
