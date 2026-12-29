import { check } from 'k6';
import exec from 'k6/execution';
import http from 'k6/http';
import { Trend } from 'k6/metrics';

const base = __ENV.BASE_URL || 'http://127.0.0.1:8080';
const endpoint = __ENV.ENDPOINT || 'health';
const seconds = Number(__ENV.MEASURE_SECONDS || 10);
const vus = Number(__ENV.VUS || 1);
const warmup = 3;
const uuid = /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i;
const latency = new Trend('endpoint_duration', true);
const json = { 'Content-Type': 'application/json' };

if (!['health', 'create', 'read'].includes(endpoint) || !Number.isInteger(seconds) || seconds < 1) {
    throw new Error('Use ENDPOINT=health|create|read and a positive integer MEASURE_SECONDS');
}

export const options = {
    scenarios: {
        load: {
            executor: 'constant-vus',
            vus,
            duration: `${warmup + seconds}s`,
        },
    },
    maxRedirects: 0,
    summaryTrendStats: ['avg', 'med', 'p(95)', 'p(99)', 'max'],
    thresholds: { checks: ['rate==1'] },
};

function createUser(data, suffix) {
    const username = `k6_${data.run}_${suffix}`;
    return http.post(`${base}/api/v1/users`, JSON.stringify({
        username,
        email: `${username}@example.org`,
        password: data.password,
        first_name: 'Load',
    }), { headers: json, cookies: data.cookies });
}

export function setup() {
    if (endpoint === 'health') return {};
    const email = __ENV.ADMIN_EMAIL;
    const password = __ENV.ADMIN_PASSWORD;
    if (!email || !password) throw new Error('Set ADMIN_EMAIL and ADMIN_PASSWORD');
    const login = http.post(`${base}/api/v1/auth/email/login`,
        JSON.stringify({ email, password }), { headers: json });
    if (login.status !== 200 || !login.cookies.access_token) {
        throw new Error(`Admin login failed (HTTP ${login.status})`);
    }

    const data = {
        cookies: { access_token: { value: login.cookies.access_token[0].value, replace: true } },
        run: Date.now().toString(36),
        password: crypto.randomUUID(),
        ids: [],
    };
    if (endpoint === 'read') {
        for (let i = 0; i < 16; i++) {
            const response = createUser(data, `seed_${i}`);
            if (response.status !== 201 || !uuid.test(response.json('user_id'))) {
                throw new Error(`Could not seed read targets (HTTP ${response.status})`);
            }
            data.ids.push(response.json('user_id'));
        }
    }
    return data;
}

export default function (data) {
    let response, valid;
    if (endpoint === 'health') {
        response = http.get(`${base}/health`);
        valid = response.status === 200 && response.json('status') === 'ok';
    } else if (endpoint === 'create') {
        response = createUser(data, exec.scenario.iterationInTest);
        valid = response.status === 201 && uuid.test(response.json('user_id'));
    } else {
        const id = data.ids[exec.scenario.iterationInTest % data.ids.length];
        response = http.get(`${base}/api/v1/users/${id}`, {
            cookies: data.cookies,
            tags: { name: 'GET /api/v1/users/{id}' },
        });
        valid = response.status === 200 && response.json('id') === id;
    }

    // Count completions in a fixed window, excluding setup, warm-up and drain.
    const elapsed = Date.now() - exec.scenario.startTime;
    if (elapsed >= warmup * 1000 && elapsed < (warmup + seconds) * 1000) {
        latency.add(response.timings.duration);
        check(valid, { 'expected status and body': ok => ok });
    }
}

export function handleSummary({ metrics }) {
    const checks = metrics.checks?.values;
    if (!checks || !metrics.endpoint_duration) return { stderr: 'No measured requests\n' };
    const result = {
        endpoint,
        vus,
        seconds,
        successes: checks.passes,
        failures: checks.fails,
        rps: checks.passes / seconds,
        latency_ms: metrics.endpoint_duration.values,
    };
    return { stdout: JSON.stringify(result) + '\n' };
}
