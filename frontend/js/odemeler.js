import { apiFetch } from './api.js';
import { escapeHtml, formatCurrency, showToast } from './ui.js';

let phoneFilter = '';

export async function renderOdemeler(container) {
    container.innerHTML = `<div class="card">Yükleniyor...</div>`;

    try {
        const q = phoneFilter ? `?telefon=${encodeURIComponent(phoneFilter)}` : '';
        const list = await apiFetch(`/api/odemeler${q}`);

        container.innerHTML = `
            <div class="card">
                <div class="row-between">
                    <h3 class="card-title" style="margin-bottom:0;">Ödeme Durumları</h3>
                    <form id="payment-search-form" class="row gap-sm">
                        <input
                            id="payment-phone-input"
                            type="text"
                            class="input"
                            placeholder="Telefon ile filtrele..."
                            value="${escapeHtml(phoneFilter)}"
                            style="max-width:220px;"
                        >
                        <button type="submit" class="btn">Filtrele</button>
                    </form>
                </div>
            </div>

            <div class="table-wrap">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>Rez. #</th>
                            <th>Müşteri</th>
                            <th>Oda</th>
                            <th>Tutar</th>
                            <th>Ödeme Alındı mı?</th>
                            <th class="text-right">İşlem</th>
                        </tr>
                    </thead>
                    <tbody>
                        ${
                            list.length === 0
                                ? `<tr><td colspan="6" class="empty-state">Kayıt bulunamadı.</td></tr>`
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
                                <td><strong>${formatCurrency(r.toplam_ucret)}</strong></td>
                                <td>
                                    ${
                                        r.odendi_mi
                                            ? '<span class="badge badge-dark">Evet</span>'
                                            : '<span class="badge">Hayır</span>'
                                    }
                                </td>
                                <td class="text-right">
                                    ${
                                        r.odendi_mi
                                            ? '<span class="text-muted">-</span>'
                                            : `<button type="button" class="btn btn-sm btn-primary pay-btn" data-id="${r.rezervasyon_id}">Ödeme Alındı İşaretle</button>`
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

        document.getElementById('payment-search-form').addEventListener('submit', (e) => {
            e.preventDefault();
            phoneFilter = document.getElementById('payment-phone-input').value.trim();
            renderOdemeler(container);
        });

        container.querySelectorAll('.pay-btn').forEach((btn) => {
            btn.addEventListener('click', async () => {
                try {
                    await apiFetch(`/api/odemeler/${btn.dataset.id}/ode`, { method: 'POST' });
                    showToast('Ödeme alındı olarak işaretlendi.', true);
                    renderOdemeler(container);
                } catch (err) {
                    showToast(err.message);
                }
            });
        });
    } catch (err) {
        container.innerHTML = `<div class="error-box">${escapeHtml(err.message)}</div>`;
    }
}
