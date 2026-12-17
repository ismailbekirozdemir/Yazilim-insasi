import { apiFetch } from './api.js';
import { closeModal, escapeHtml, openModal, showToast, statusBadge } from './ui.js';

let currentFilter = 'Tümü';

const DURUMLAR = ['Tümü', 'Müsait', 'Dolu', 'Temizlenecek', 'Bakımda'];

export async function renderOdalar(container) {
    container.innerHTML = `<div class="card">Yükleniyor...</div>`;

    try {
        const odalar = await apiFetch('/api/odalar');
        const filtered =
            currentFilter === 'Tümü'
                ? odalar
                : odalar.filter((o) => o.oda_durum === currentFilter);

        container.innerHTML = `
            <div class="card">
                <div class="row-between">
                    <div class="chip-group">
                        ${DURUMLAR.map(
                            (d) => `
                            <button type="button" class="chip ${currentFilter === d ? 'active' : ''}" data-filter="${d}">
                                ${d}
                            </button>
                        `,
                        ).join('')}
                    </div>
                    <button type="button" id="add-room-btn" class="btn btn-primary">
                        + Yeni Oda Ekle
                    </button>
                </div>
            </div>

            <div class="card">
                <h3 class="card-title">Tarih Aralığı Müsaitlik Kontrolü</h3>
                <form id="availability-form" class="row gap-sm" style="flex-wrap:wrap;">
                    <select id="avail-room" class="input" style="max-width:180px;" required>
                        ${odalar
                            .map(
                                (o) =>
                                    `<option value="${o.oda_id}">Oda ${escapeHtml(o.oda_no)} (${o.oda_kapasite} Kişi)</option>`,
                            )
                            .join('')}
                    </select>
                    <input type="date" id="avail-start" class="input" style="max-width:170px;" required>
                    <input type="date" id="avail-end" class="input" style="max-width:170px;" required>
                    <button type="submit" class="btn">Kontrol Et</button>
                    <span id="avail-result" class="text-muted"></span>
                </form>
            </div>

            <div class="table-wrap">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>Oda No</th>
                            <th>Kapasite</th>
                            <th>Durum</th>
                            <th>Durum Değiştir</th>
                            <th class="text-right">İşlem</th>
                        </tr>
                    </thead>
                    <tbody>
                        ${
                            filtered.length === 0
                                ? `<tr><td colspan="5" class="empty-state">Kayıtlı oda bulunamadı.</td></tr>`
                                : filtered
                                      .map(
                                          (o) => `
                            <tr>
                                <td><strong>${escapeHtml(o.oda_no)}</strong></td>
                                <td>${o.oda_kapasite} Kişi</td>
                                <td>${statusBadge(o.oda_durum)}</td>
                                <td>
                                    <select class="input input-sm room-status-select" data-id="${o.oda_id}" style="max-width:150px;">
                                        ${['Müsait', 'Dolu', 'Temizlenecek', 'Bakımda']
                                            .map(
                                                (st) =>
                                                    `<option value="${st}" ${o.oda_durum === st ? 'selected' : ''}>${st}</option>`,
                                            )
                                            .join('')}
                                    </select>
                                </td>
                                <td class="text-right">
                                    ${
                                        o.oda_durum === 'Temizlenecek'
                                            ? `<button type="button" class="btn btn-sm btn-primary clean-done-btn" data-no="${escapeHtml(o.oda_no)}">Temizlik Tamamlandı</button>`
                                            : `<span class="text-muted">-</span>`
                                    }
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

        container.querySelectorAll('[data-filter]').forEach((btn) => {
            btn.addEventListener('click', () => {
                currentFilter = btn.dataset.filter;
                renderOdalar(container);
            });
        });

        document.getElementById('add-room-btn').addEventListener('click', () => {
            openAddRoomModal(() => renderOdalar(container));
        });

        const availForm = document.getElementById('availability-form');
        if (availForm && odalar.length > 0) {
            availForm.addEventListener('submit', async (e) => {
                e.preventDefault();
                const roomId = document.getElementById('avail-room').value;
                const giris = document.getElementById('avail-start').value;
                const cikis = document.getElementById('avail-end').value;
                const resultEl = document.getElementById('avail-result');
                try {
                    const res = await apiFetch(
                        `/api/odalar/${roomId}/musaitlik?giris_tarihi=${giris}&cikis_tarihi=${cikis}`,
                    );
                    resultEl.textContent = res.musait
                        ? 'Seçilen tarihlerde MÜSAİT.'
                        : 'Seçilen tarihlerde DOLU / ÇAKIŞMA VAR.';
                } catch (err) {
                    resultEl.textContent = err.message;
                }
            });
        }

        container.querySelectorAll('.room-status-select').forEach((sel) => {
            sel.addEventListener('change', async () => {
                try {
                    await apiFetch(`/api/odalar/${sel.dataset.id}/durum`, {
                        method: 'PATCH',
                        body: JSON.stringify({ oda_durum: sel.value }),
                    });
                    showToast('Oda durumu güncellendi.', true);
                    renderOdalar(container);
                } catch (err) {
                    showToast(err.message);
                }
            });
        });

        container.querySelectorAll('.clean-done-btn').forEach((btn) => {
            btn.addEventListener('click', async () => {
                try {
                    await apiFetch(
                        `/api/odalar/${encodeURIComponent(btn.dataset.no)}/temizlik-tamamla`,
                        { method: 'POST' },
                    );
                    showToast('Temizlik tamamlandı.', true);
                    renderOdalar(container);
                } catch (err) {
                    showToast(err.message);
                }
            });
        });
    } catch (err) {
        container.innerHTML = `<div class="error-box">${escapeHtml(err.message)}</div>`;
    }
}

function openAddRoomModal(onSuccess) {
    openModal(
        'Yeni Oda Ekle',
        `
        <form id="new-room-form" class="modal-form">
            <div class="form-group">
                <label for="new-room-no">Oda Numarası</label>
                <input id="new-room-no" type="text" class="input" placeholder="101" required>
            </div>
            <div class="form-group">
                <label for="new-room-cap">Kapasite (Kişi)</label>
                <input id="new-room-cap" type="number" min="1" max="20" class="input" value="2" required>
            </div>
            <button type="submit" class="btn btn-primary btn-full mt-sm">Odayı Kaydet</button>
        </form>
        `,
        (body) => {
            body.querySelector('#new-room-form').addEventListener('submit', async (e) => {
                e.preventDefault();
                const oda_no = body.querySelector('#new-room-no').value.trim();
                const oda_kapasite = parseInt(body.querySelector('#new-room-cap').value, 10);
                try {
                    await apiFetch('/api/odalar', {
                        method: 'POST',
                        body: JSON.stringify({ oda_no, oda_kapasite }),
                    });
                    closeModal();
                    showToast('Oda eklendi.', true);
                    onSuccess();
                } catch (err) {
                    showToast(err.message);
                }
            });
        },
    );
}
