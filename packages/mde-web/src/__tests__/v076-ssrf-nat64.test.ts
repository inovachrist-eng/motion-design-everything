import { describe, expect, it } from 'vitest';
import { isPublicIp } from '../safe-fetch.ts';

describe('v0.7.6 SSRF NAT64 IPv6 guard', () => {
  it('allows public IPv4 addresses embedded in NAT64 prefixes (64:ff9c::/96 and 64:ff9b::/96)', () => {
    expect(isPublicIp('64:ff9c::251b:e349')).toBe(true); // 37.27.227.73 (Freesound CDN example)
    expect(isPublicIp('64:ff9b::0808:0808')).toBe(true); // 8.8.8.8
    expect(isPublicIp('64:ff9c::0101:0101')).toBe(true); // 1.1.1.1
  });

  it('still blocks loopback, private, and link-local IPv4 embedded in NAT64 prefixes', () => {
    expect(isPublicIp('64:ff9b::7f00:1')).toBe(false); // 127.0.0.1
    expect(isPublicIp('64:ff9c::7f00:0001')).toBe(false); // 127.0.0.1
    expect(isPublicIp('64:ff9c::0a00:0001')).toBe(false); // 10.0.0.1
    expect(isPublicIp('64:ff9c::c0a8:0101')).toBe(false); // 192.168.1.1
    expect(isPublicIp('64:ff9c::a9fe:a9fe')).toBe(false); // 169.254.169.254
    expect(isPublicIp('64:ff9c::ac10:0001')).toBe(false); // 172.16.0.1
  });
});
