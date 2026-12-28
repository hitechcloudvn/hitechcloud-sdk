#!/usr/bin/env node
// LEGACY EXAMPLE - not maintained.
// Use the official HiTechCloud MCP server: https://mcp.hitechcloud.vn/mcp
// (OAuth 2.1 or personal access token). Setup: https://developers.hitechcloud.vn/ket-noi-mcp
// VÍ DỤ CŨ - không còn duy trì. Hãy dùng MCP chính thức: https://mcp.hitechcloud.vn/mcp
/**
 * HiTechCloud MCP Server
 * Model Context Protocol server for HiTechCloud User API
 */
const { Server } = require('@modelcontextprotocol/sdk/server/index.js');
const { StdioServerTransport } = require('@modelcontextprotocol/sdk/server/stdio.js');

const API_BASE = process.env.HITECHCLOUD_BASE_URL || 'https://developers.hitechcloud.vn';
const API_KEY = process.env.HITECHCLOUD_API_KEY;

async function apiCall(method, path, body = null) {
    const url = `${API_BASE}${path}`;
    const headers = {
        'Authorization': `Basic ${Buffer.from(API_KEY + ':').toString('base64')}`,
        'Content-Type': 'application/json',
        'User-Agent': 'HiTechCloud-MCP/1.0'
    };
    const opts = { method, headers };
    if (body) opts.body = JSON.stringify(body);
    const res = await fetch(url, opts);
    return res.json();
}

const TOOLS = [
    {
        name: 'list_services',
        description: 'List all HiTechCloud services',
        inputSchema: { type: 'object', properties: {} }
    },
    {
        name: 'get_service',
        description: 'Get details of a specific service',
        inputSchema: {
            type: 'object',
            properties: { id: { type: 'number', description: 'Service ID' } },
            required: ['id']
        }
    },
    {
        name: 'start_service',
        description: 'Start a stopped service',
        inputSchema: {
            type: 'object',
            properties: { id: { type: 'number', description: 'Service ID' } },
            required: ['id']
        }
    },
    {
        name: 'stop_service',
        description: 'Stop a running service',
        inputSchema: {
            type: 'object',
            properties: { id: { type: 'number', description: 'Service ID' } },
            required: ['id']
        }
    },
    {
        name: 'reboot_service',
        description: 'Reboot a service',
        inputSchema: {
            type: 'object',
            properties: { id: { type: 'number', description: 'Service ID' } },
            required: ['id']
        }
    },
    {
        name: 'list_dns_zones',
        description: 'List all DNS zones',
        inputSchema: { type: 'object', properties: {} }
    },
    {
        name: 'list_domains',
        description: 'List all domains',
        inputSchema: { type: 'object', properties: {} }
    },
    {
        name: 'list_invoices',
        description: 'List all invoices',
        inputSchema: { type: 'object', properties: {} }
    }
];

const HANDLERS = {
    list_services: () => apiCall('GET', '/api/service'),
    get_service: (args) => apiCall('GET', `/api/service/${args.id}`),
    start_service: (args) => apiCall('POST', `/api/service/${args.id}/poweron`),
    stop_service: (args) => apiCall('POST', `/api/service/${args.id}/poweroff`),
    reboot_service: (args) => apiCall('POST', `/api/service/${args.id}/reboot`),
    list_dns_zones: () => apiCall('GET', '/api/dns'),
    list_domains: () => apiCall('GET', '/api/domain'),
    list_invoices: () => apiCall('GET', '/api/invoice'),
};

async function main() {
    const server = new Server(
        { name: 'hitechcloud', version: '1.0.1' },
        { capabilities: { tools: {} } }
    );

    server.setRequestHandler('tools/list', async () => ({ tools: TOOLS }));

    server.setRequestHandler('tools/call', async (request) => {
        const { name, arguments: args } = request.params;
        const handler = HANDLERS[name];
        if (!handler) throw new Error(`Unknown tool: ${name}`);
        const result = await handler(args || {});
        return { content: [{ type: 'text', text: JSON.stringify(result, null, 2) }] };
    });

    const transport = new StdioServerTransport();
    await server.connect(transport);
    console.error('HiTechCloud MCP server running on stdio');
}

main().catch(console.error);
