import { apiFetch } from './api.js';

export function showLoginView() {
    document.getElementById('login-view').classList.remove('hidden');
    document.getElementById('app-view').classList.add('hidden');
}

export function showAppView(admin) {
    document.getElementById('login-view').classList.add('hidden');
    document.getElementById('app-view').classList.remove('hidden');

    const nameEl = document.getElementById('admin-display-name');
    const userEl = document.getElementById('admin-username');
    if (nameEl) nameEl.textContent = admin.ad_soyad || admin.kullanici_adi;
    if (userEl) userEl.textContent = `@${admin.kullanici_adi}`;
}

export async function checkSession() {
    try {
        return await apiFetch('/api/auth/me');
    } catch {
        return null;
    }
}

export function initLoginForm(onSuccess) {
    const form = document.getElementById('login-form');
    const errBox = document.getElementById('login-error');
    const btn = document.getElementById('login-submit-btn');

    form.addEventListener('submit', async (e) => {
        e.preventDefault();
        errBox.classList.add('hidden');
        errBox.textContent = '';
        btn.disabled = true;
        btn.textContent = 'Giriş yapılıyor...';

        const kullanici_adi = document.getElementById('login-username').value.trim();
        const sifre = document.getElementById('login-password').value;

        try {
            const admin = await apiFetch('/api/auth/login', {
                method: 'POST',
                body: JSON.stringify({ kullanici_adi, sifre }),
            });
            form.reset();
            onSuccess(admin);
        } catch (err) {
            errBox.textContent = err.message;
            errBox.classList.remove('hidden');
        } finally {
            btn.disabled = false;
            btn.textContent = 'Giriş Yap';
        }
    });
}

export async function logout(onLogout) {
    try {
        await apiFetch('/api/auth/logout', { method: 'POST' });
    } catch {
        // Oturum zaten sonlanmış olabilir
    }
    onLogout();
}
