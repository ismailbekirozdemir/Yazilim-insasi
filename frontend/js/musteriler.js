import { apiFetch } from './api.js';
import { closeModal, escapeHtml, formatDate, maskTc, openModal, showToast } from './ui.js';

let searchTerm = '';

export async function renderMusteriler(container) {
    container.innerHTML = `<div class="card">Yükleniyor...</div>`;

    try {
        const query = searchTerm ? `?q=${encodeURIComponent(searchTerm)}` : '';
        const musteriler = await apiFetch(`/api/musteriler${query}`);

        container.innerHTML = `
            <div class="card">
                <div class="row-between">
                    <form id="customer-search-form" class="row gap-sm" style="flex:1; max-width:440px;">
                        <input
                            id="customer-search-input"
                            type="text"
                            class="input"
                            placeholder="Ad, soyad, TC veya telefon ile ara..."
                            value="${escapeHtml(searchTerm)}"
                        >
                        <button type="submit" class="btn">Ara</button>
                    </form>
                    <button type="button" id="add-customer-btn" class="btn btn-primary">
                        + Yeni Müşteri Ekle
                    </button>
                </div>
            </div>

            <div class="table-wrap">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>ID</th>
                            <th>Ad Soyad</th>
                            <th>TC Kimlik</th>
                            <th>Telefon</th>
                            <th>Doğum Tarihi</th>
                            <th>E-Posta</th>
                        </tr>
                    </thead>
                    <tbody>
                        ${
                            musteriler.length === 0
                                ? `<tr><td colspan="6" class="empty-state">Müşteri kaydı bulunamadı.</td></tr>`
                                : musteriler
                                      .map(
                                          (m) => `
                            <tr>
                                <td>#${m.musteri_id}</td>
                                <td><strong>${escapeHtml(m.ad)} ${escapeHtml(m.soyad)}</strong></td>
                                <td title="${escapeHtml(m.tc_kimlik)}">${escapeHtml(maskTc(m.tc_kimlik))}</td>
                                <td>${escapeHtml(m.telefon)}</td>
                                <td>${formatDate(m.dogum_tarihi)}</td>
                                <td>${escapeHtml(m.e_mail || '-')}</td>
                            </tr>
                        `,
                                      )
                                      .join('')
                        }
                    </tbody>
                </table>
            </div>
        `;

        document.getElementById('customer-search-form').addEventListener('submit', (e) => {
            e.preventDefault();
            searchTerm = document.getElementById('customer-search-input').value.trim();
            renderMusteriler(container);
        });

        document.getElementById('add-customer-btn').addEventListener('click', () => {
            openAddCustomerModal(() => renderMusteriler(container));
        });
    } catch (err) {
        container.innerHTML = `<div class="error-box">${escapeHtml(err.message)}</div>`;
    }
}

function openAddCustomerModal(onSuccess) {
    openModal(
        'Yeni Müşteri Ekle',
        `
        <form id="new-customer-form" class="modal-form">
            <div class="modal-grid-2">
                <div class="form-group">
                    <label for="cust-ad">Ad</label>
                    <input id="cust-ad" type="text" class="input" required>
                </div>
                <div class="form-group">
                    <label for="cust-soyad">Soyad</label>
                    <input id="cust-soyad" type="text" class="input" required>
                </div>
            </div>
            <div class="modal-grid-2">
                <div class="form-group">
                    <label for="cust-tc">TC Kimlik (11 Hane)</label>
                    <input id="cust-tc" type="text" maxlength="11" minlength="11" class="input" required>
                </div>
                <div class="form-group">
                    <label for="cust-tel">Telefon</label>
                    <input id="cust-tel" type="text" class="input" placeholder="05xx..." required>
                </div>
            </div>
            <div class="modal-grid-2">
                <div class="form-group">
                    <label for="cust-dob">Doğum Tarihi</label>
                    <input id="cust-dob" type="date" class="input" required>
                </div>
                <div class="form-group">
                    <label for="cust-email">E-Posta (İsteğe Bağlı)</label>
                    <input id="cust-email" type="email" class="input">
                </div>
            </div>
            <button type="submit" class="btn btn-primary btn-full mt-sm">Müşteriyi Kaydet</button>
        </form>
        `,
        (body) => {
            body.querySelector('#new-customer-form').addEventListener('submit', async (e) => {
                e.preventDefault();
                const payload = {
                    ad: body.querySelector('#cust-ad').value.trim(),
                    soyad: body.querySelector('#cust-soyad').value.trim(),
                    tc_kimlik: body.querySelector('#cust-tc').value.trim(),
                    telefon: body.querySelector('#cust-tel').value.trim(),
                    dogum_tarihi: body.querySelector('#cust-dob').value,
                    e_mail: body.querySelector('#cust-email').value.trim() || null,
                };
                try {
                    await apiFetch('/api/musteriler', {
                        method: 'POST',
                        body: JSON.stringify(payload),
                    });
                    closeModal();
                    showToast('Müşteri kaydedildi.', true);
                    onSuccess();
                } catch (err) {
                    showToast(err.message);
                }
            });
        },
    );
}
