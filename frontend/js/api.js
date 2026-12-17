let unauthorizedHandler = null;

export function setUnauthorizedHandler(fn) {
    unauthorizedHandler = fn;
}

export async function apiFetch(url, options = {}) {
    const config = {
        credentials: 'same-origin',
        ...options,
        headers: {
            'Content-Type': 'application/json',
            ...(options.headers || {}),
        },
    };

    const res = await fetch(url, config);

    if (res.status === 401 && unauthorizedHandler && !url.startsWith('/api/auth/login')) {
        unauthorizedHandler();
    }

    const text = await res.text();
    let data = null;
    if (text) {
        try {
            data = JSON.parse(text);
        } catch {
            data = { error: text };
        }
    }

    if (!res.ok) {
        const message = (data && data.error) ? data.error : `İstek başarısız (${res.status})`;
        throw new Error(message);
    }

    return data;
}
