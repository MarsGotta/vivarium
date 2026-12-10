#!/usr/bin/env node
// The app starts this fake agent with the MCP configuration on an anonymous pipe.
import { readFileSync } from 'node:fs';
import { createConnection } from 'node:net';

const configuration = readFileSync(0);
const relay = createConnection({
  host: '127.0.0.1',
  port: Number(process.env.VIVARIUM_DEBUG_MCP_AGENT_PORT),
});
relay.end(configuration);
