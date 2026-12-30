import test from 'node:test';
import assert from 'node:assert/strict';
import { createUeSocket } from './ueSocket.js';

test('createUeSocket returns connect, sendCommand, and close helpers', () => {
  const client = createUeSocket({ sessionId: 'test-session' });
  assert.equal(typeof client.connect, 'function');
  assert.equal(typeof client.sendCommand, 'function');
  assert.equal(typeof client.close, 'function');
});

test('sendCommand returns false when socket is not connected', () => {
  const client = createUeSocket({ sessionId: 'test-session' });
  assert.equal(client.sendCommand('pause', { reason: 'discussion' }), false);
});
