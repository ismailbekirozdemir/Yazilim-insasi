import { apiFetch } from './api.js';
import {
    closeModal,
    escapeHtml,
    formatCurrency,
    formatDate,
    openModal,
    showToast,
    statusBadge,
} from './ui.js';

let currentStatus = 'Tümü';
const STATUS_LIST = ['Tümü', 'Onaylandi', 'Aktif', 'Tamamlandı', 'İptal'];

export async function renderRezervasyonlar(container) {
    container.innerHTML = `<div class="card">Yükleniyor...</div>`;

    try {
        const query =
            currentStatus !== 'Tümü' ? `?durum=${encodeURIComponent(currentStatus)}` : '';
        const list = await apiFetch(`/api/rezervasyonlar${query}`);

        container.innerHTML = `
            <div class="card">
                <div class="row-between">
                    <div class="chip-group">
                        ${STATUS_LIST.map(
                            (st) => `
                            <button type="button" class="chip ${currentStatus === st ? 'active' : ''}" data-status="${st}">
                                ${st}
                            </button>
                        `,
                        ).join('')}
                    </div>
                    <button type="button" id="add-rez-btn" class="btn btn-primary">
                        + Yeni Rezervasyon
                    </button>
                </div>
            </div>

            <div class="table-wrap">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>#</th>
                            <th>Müşteri</th>
                            <th>Oda</th>
                            <th>Giriş - Çıkış</th>
                            <th>Tutar</th>
                            <th>Ödeme Alındı mı?</th>
                            <th>Durum</th>
                            <th class="text-right">İşlemler</th>
                        </tr>
                    </thead>
                    <tbody>
                        ${
                            list.length === 0
                                ? `<tr><td colspan="8" class="empty-state">Rezervasyon bulunamadı.</td></tr>`
                                : list
                                      .map(
                                          (r) => `
                            <tr>
                                <td>#${r.rezervasyon_id}</td>
                                <td>
                                    <strong>${escapeHtml(r.musteri_ad_soyad)}</strong><br>
                                    <span class="text-muted">${escapeHtml(r.musteri_telefon)}</span>
                                </td>
                                <td>Oda ${escapeHtml(r.oda_no)}</td>
                                <td>${formatDate(r.giris_tarihi)} → ${formatDate(r.cikis_tarihi)}</td>
                                <td>${formatCurrency(r.toplam_ucret)}</td>
                                <td>${r.odendi_mi ? '<span class="badge badge-dark">Evet</span>' : '<span class="badge">Hayır</span>'}</td>
                                <td>${statusBadge(r.durum)}</td>
                                <td class="text-right">
                                    <div class="row gap-sm" style="justify-content:flex-end;">
                                        ${
                                            r.durum === 'Onaylandi'
                                                ? `<button type="button" class="btn btn-sm btn-primary rez-action" data-id="${r.rezervasyon_id}" data-act="giris">Giriş Yap</button>`
                                                : ''
                                        }
                                        ${
                                            r.durum === 'Aktif'
                                                ? `<button type="button" class="btn btn-sm btn-primary rez-action" data-id="${r.rezervasyon_id}" data-act="cikis">Çıkış Yap</button>`
                                                : ''
                                        }
                                        ${
                                            r.durum === 'Onaylandi' || r.durum === 'Aktif'
                                                ? `<button type="button" class="btn btn-sm rez-action" data-id="${r.rezervasyon_id}" data-act="iptal">İptal</button>`
                                                : ''
                                        }
                                    </div>
                                </td>
                            </tr>
                        `,
                                      )
                                      .join('')
                        }
                    </tbody>
                </table>
            </div>
        `;

        container.querySelectorAll('[data-status]').forEach((btn) => {
            btn.addEventListener('click', () => {
                currentStatus = btn.dataset.status;
                renderRezervasyonlar(container);
            });
        });

        document.getElementById('add-rez-btn').addEventListener('click', () => {
            openNewReservationModal(() => renderRezervasyonlar(container));
        });

        container.querySelectorAll('.rez-action').forEach((btn) => {
            btn.addEventListener('click', async () => {
                const { id, act } = btn.dataset;
                try {
                    const res = await apiFetch(`/api/rezervasyonlar/${id}/${act}`, {
                        method: 'POST',
                    });
                    showToast(res.mesaj || 'İşlem tamamlandı.', true);
                    renderRezervasyonlar(container);
                } catch (err) {
                    showToast(err.message);
                }
            });
        });
    } catch (err) {
        container.innerHTML = `<div class="error-box">${escapeHtml(err.message)}</div>`;
    }
}

async function openNewReservationModal(onSuccess) {
    try {
        const [musteriler, odalar] = await Promise.all([
            apiFetch('/api/musteriler'),
            apiFetch('/api/odalar'),
        ]);

        if (musteriler.length === 0 || odalar.length === 0) {
            showToast('Önce en az 1 müşteri ve 1 oda eklemelisiniz.');
            return;
        }

        openModal(
            'Yeni Rezervasyon Oluştur',
            `
            <form id="new-rez-form" class="modal-form">
                <div class="form-group">
                    <label for="rez-musteri">Ana Müşteri</label>
                    <select id="rez-musteri" class="input" required>
                        ${musteriler
                            .map(
                                (m) =>
                                    `<option value="${m.musteri_id}">${escapeHtml(m.ad)} ${escapeHtml(m.soyad)} (${escapeHtml(m.telefon)})</option>`,
                            )
                            .join('')}
                    </select>
                </div>
                <div class="form-group">
                    <label for="rez-oda">Oda</label>
                    <select id="rez-oda" class="input" required>
                        ${odalar
                            .map(
                                (o) =>
                                    `<option value="${o.oda_id}">Oda ${escapeHtml(o.oda_no)} — ${o.oda_kapasite} Kişi (${escapeHtml(o.oda_durum)})</option>`,
                            )
                            .join('')}
                    </select>
                </div>
                <div class="modal-grid-2">
                    <div class="form-group">
                        <label for="rez-giris">Giriş Tarihi</label>
                        <input id="rez-giris" type="date" class="input" required>
                    </div>
                    <div class="form-group">
                        <label for="rez-cikis">Çıkış Tarihi</label>
                        <input id="rez-cikis" type="date" class="input" required>
                    </div>
                </div>
                <div class="modal-grid-2">
                    <div class="form-group">
                        <label for="rez-ucret">Toplam Ücret (₺)</label>
                        <input id="rez-ucret" type="number" step="0.01" min="0" class="input" value="1500.00" required>
                    </div>
                    <div class="form-group">
                        <label for="rez-odendi">Ödeme Alındı mı?</label>
                        <select id="rez-odendi" class="input">
                            <option value="false">Hayır</option>
                            <option value="true">Evet</option>
                        </select>
                    </div>
                </div>
                <button type="submit" class="btn btn-primary btn-full mt-sm">Rezervasyonu Kaydet</button>
            </form>
            `,
            (body) => {
                body.querySelector('#new-rez-form').addEventListener('submit', async (e) => {
                    e.preventDefault();
                    const payload = {
                        musteri_id: parseInt(body.querySelector('#rez-musteri').value, 10),
                        oda_id: parseInt(body.querySelector('#rez-oda').value, 10),
                        giris_tarihi: body.querySelector('#rez-giris').value,
                        cikis_tarihi: body.querySelector('#rez-cikis').value,
                        toplam_ucret: body.querySelector('#rez-ucret').value,
                        odendi_mi: body.querySelector('#rez-odendi').value === 'true',
                    };
                    try {
                        await apiFetch('/api/rezervasyonlar', {
                            method: 'POST',
                            body: JSON.stringify(payload),
                        });
                        closeModal();
                        showToast('Rezervasyon oluşturuldu.', true);
                        onSuccess();
                    } catch (err) {
                        showToast(err.message);
                    }
                });
            },
        );
    } catch (err) {
        showToast(err.message);
    }
}
