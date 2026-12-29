export function escapeHtml(str) {
    if (str === null || str === undefined) return '';
    return String(str)
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;')
        .replace(/'/g, '&#039;');
}

export function formatCurrency(value) {
    const num = Number(value || 0);
    if (Number.isNaN(num)) return '0,00 ₺';
    return new Intl.NumberFormat('tr-TR', {
        style: 'currency',
        currency: 'TRY',
        minimumFractionDigits: 2,
    }).format(num);
}

export function formatDate(value) {
    if (!value) return '-';
    return String(value).slice(0, 10);
}

export function maskTc(tc) {
    if (tc === null || tc === undefined) return '-';
    const cleaned = String(tc).trim();
    if (!cleaned) return '-';
    if (cleaned.length <= 3) return cleaned;
    return cleaned.slice(0, 3) + '*'.repeat(cleaned.length - 3);
}

export function statusBadge(status) {
    const s = status || 'Bilinmiyor';
    const isDark = s === 'Aktif' || s === 'Dolu';
    return `<span class="badge ${isDark ? 'badge-dark' : ''}">${escapeHtml(s)}</span>`;
}

export function showToast(message, isPrimary = false) {
    const root = document.getElementById('toast-root');
    if (!root) return;

    const el = document.createElement('div');
    el.className = `toast ${isPrimary ? 'toast-dark' : ''}`;
    el.textContent = message;
    root.appendChild(el);

    setTimeout(() => {
        el.remove();
    }, 3200);
}

export function closeModal() {
    const root = document.getElementById('modal-root');
    if (root) {
        root.innerHTML = '';
    }
}

export function openModal(title, bodyHtml, onMount) {
    const root = document.getElementById('modal-root');
    if (!root) return;

    root.innerHTML = `
        <div class="modal-backdrop" id="modal-backdrop">
            <div class="modal-dialog" role="dialog" aria-modal="true">
                <div class="modal-header">
                    <h3>${escapeHtml(title)}</h3>
                    <button type="button" class="btn btn-sm" id="modal-close-btn">Kapat</button>
                </div>
                <div id="modal-body">${bodyHtml}</div>
            </div>
        </div>
    `;

    const closeBtn = document.getElementById('modal-close-btn');
    const backdrop = document.getElementById('modal-backdrop');

    closeBtn.addEventListener('click', closeModal);
    backdrop.addEventListener('click', (e) => {
        if (e.target === backdrop) {
            closeModal();
        }
    });

    if (typeof onMount === 'function') {
        onMount(document.getElementById('modal-body'));
    }
}
