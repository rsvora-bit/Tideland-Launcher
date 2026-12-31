import test from 'node:test';
import assert from 'node:assert/strict';
import { compareVersions } from './semver.ts';

test('versions follow the order of semver.org including pre-releases', () => {
  const order = ['0.9.9', 'v1.0.0-alpha', '1.0.0-alpha.1', '1.0.0-alpha.beta', '1.0.0-beta', '1.0.0-beta.2', '1.0.0-beta.11', '1.0.0-rc.1', 'v1.0.0', '1.0.1', '1.10.0'];
  for (let i = 0; i < order.length; i += 1)
    for (let j = 0; j < order.length; j += 1)
      assert.equal(Math.sign(compareVersions(order[i], order[j])), Math.sign(i - j), `${order[i]} against ${order[j]}`);
});
test('prefix, build data and missing numbers do not matter', () => {
  assert.equal(compareVersions('V0.7', '0.7.0+build.5'), 0);
});
