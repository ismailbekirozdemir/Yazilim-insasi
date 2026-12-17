import { apiFetch, setUnauthorizedHandler } from './api.js';
import { escapeHtml, formatCurrency, showToast, statusBadge } from './ui.js';

function todayOffset(days = 0) {
    const d = new Date();
    d.setDate(d.getDate() + days);
    return d.toISOString().slice(0, 10);
}

function randomPrice() {
    return Math.floor(Math.random() * 4001) + 1000;
}

async function loadCustomers(selectEl, selectId = null) {
    const musteriler = await apiFetch('/api/musteriler');
    if (musteriler.length === 0) {
        selectEl.innerHTML = '<option value="">Kayıtlı müşteri yok — Hızlı Müşteri ekleyin</option>';
        return;
    }

    selectEl.innerHTML = musteriler
        .map(
            (m) =>
                `<option value="${m.musteri_id}">${escapeHtml(m.ad)} ${escapeHtml(m.soyad)} (${escapeHtml(m.telefon)})</option>`,
        )
        .join('');

    if (selectId) {
        selectEl.value = String(selectId);
    }
}

async function loadAvailableRooms(container, musteriSelect, giris, cikis) {
    container.innerHTML = `<div class="card">Müsait odalar yükleniyor...</div>`;

    try {
        const odalar = await apiFetch(
            `/api/odalar/musait?giris_tarihi=${encodeURIComponent(giris)}&cikis_tarihi=${encodeURIComponent(cikis)}`,
        );

        if (odalar.length === 0) {
            container.innerHTML = `<div class="card empty-state" style="grid-column:1/-1;">Seçilen tarihler arasında müsait oda bulunamadı.</div>`;
            return;
        }

        container.innerHTML = odalar
            .map((o) => {
                const price = randomPrice();
                return `
                    <article class="room-card">
                        <div class="room-card-head">
                            <span class="room-card-title">Oda ${escapeHtml(o.oda_no)}</span>
                            ${statusBadge(o.oda_durum)}
                        </div>
                        <div class="text-muted">Kapasite: ${o.oda_kapasite} Kişi</div>
                        <div class="room-price">${formatCurrency(price)}</div>
                        <button
                            type="button"
                            class="btn btn-primary btn-full book-room-btn"
                            data-oda-id="${o.oda_id}"
                            data-oda-no="${escapeHtml(o.oda_no)}"
                            data-price="${price}"
                        >
                            Odayı Tut
                        </button>
                    </article>
                `;
            })
            .join('');

        container.querySelectorAll('.book-room-btn').forEach((btn) => {
            btn.addEventListener('click', async () => {
                const musteriId = parseInt(musteriSelect.value, 10);
                if (!musteriId) {
                    showToast('Lütfen önce bir müşteri seçin veya Hızlı Müşteri ekleyin.');
                    return;
                }

                const odaId = parseInt(btn.dataset.odaId, 10);
                const odaNo = btn.dataset.odaNo;
                const price = Number(btn.dataset.price);

                btn.disabled = true;
                btn.textContent = 'Tutuluyor...';

                try {
                    const res = await apiFetch('/api/rezervasyonlar', {
                        method: 'POST',
                        body: JSON.stringify({
                            musteri_id: musteriId,
                            oda_id: odaId,
                            giris_tarihi: giris,
                            cikis_tarihi: cikis,
                            toplam_ucret: price.toFixed(2),
                            odendi_mi: false,
                        }),
                    });

                    showToast(
                        `Oda ${odaNo} tutuldu (#${res.rezervasyon_id}) — Tutar: ${formatCurrency(price)}`,
                        true,
                    );
                    await loadAvailableRooms(container, musteriSelect, giris, cikis);
                } catch (err) {
                    showToast(err.message);
                    btn.disabled = false;
                    btn.textContent = 'Odayı Tut';
                }
            });
        });
    } catch (err) {
        container.innerHTML = `<div class="error-box" style="grid-column:1/-1;">${escapeHtml(err.message)}</div>`;
    }
}

async function init() {
    setUnauthorizedHandler(() => {
        window.location.href = '/';
    });

    try {
        await apiFetch('/api/auth/me');
    } catch {
        window.location.href = '/';
        return;
    }

    const musteriSelect = document.getElementById('book-musteri');
    const girisInput = document.getElementById('book-giris');
    const cikisInput = document.getElementById('book-cikis');
    const roomsContainer = document.getElementById('available-rooms');
    const form = document.getElementById('booking-filter-form');

    girisInput.value = todayOffset(0);
    cikisInput.value = todayOffset(1);

    await loadCustomers(musteriSelect);
    await loadAvailableRooms(roomsContainer, musteriSelect, girisInput.value, cikisInput.value);

    form.addEventListener('submit', async (e) => {
        e.preventDefault();
        await loadAvailableRooms(roomsContainer, musteriSelect, girisInput.value, cikisInput.value);
    });

    document.getElementById('quick-customer-btn').addEventListener('click', async () => {
        const suffix = String(Date.now()).slice(-6);
        const tc = `10000${suffix}`;
        const telefon = `0555${suffix}0`.slice(0, 11);

        try {
            const res = await apiFetch('/api/musteriler', {
                method: 'POST',
                body: JSON.stringify({
                    ad: 'Misafir',
                    soyad: suffix.slice(-3),
                    tc_kimlik: tc,
                    telefon,
                    dogum_tarihi: '1995-01-01',
                    e_mail: null,
                }),
            });
            await loadCustomers(musteriSelect, res.musteri_id);
            showToast('Hızlı müşteri oluşturuldu.', true);
        } catch (err) {
            showToast(err.message);
        }
    });
}

init();
