import { apiFetch } from './api.js';
import { formatCurrency, showToast } from './ui.js';

export async function renderDashboard(container) {
    container.innerHTML = `<div class="card">Yükleniyor...</div>`;

    try {
        const data = await apiFetch('/api/raporlar/ozet');
        const o = data.oda_ozeti || {};

        container.innerHTML = `
            <div class="grid-kpi">
                <div class="stat-card">
                    <span class="stat-label">Bugün Giriş (Rez.)</span>
                    <span class="stat-value">${data.bugun_giris_rez}</span>
                </div>
                <div class="stat-card">
                    <span class="stat-label">Bugün Giriş (Kişi)</span>
                    <span class="stat-value">${data.bugun_giris_misafir}</span>
                </div>
                <div class="stat-card">
                    <span class="stat-label">Bugün Çıkış (Oda)</span>
                    <span class="stat-value">${data.bugun_cikis_oda}</span>
                </div>
                <div class="stat-card">
                    <span class="stat-label">Bugün Çıkış (Kişi)</span>
                    <span class="stat-value">${data.bugun_cikis_misafir}</span>
                </div>
                <div class="stat-card">
                    <span class="stat-label">Toplam Ödenen Ciro</span>
                    <span class="stat-value">${formatCurrency(data.toplam_ciro)}</span>
                </div>
            </div>

            <div class="card">
                <div class="row-between">
                    <h3 class="card-title" style="margin-bottom:0;">Oda Durum Özeti</h3>
                    <button type="button" id="close-overdue-btn" class="btn btn-primary">
                        Gecikmiş Çıkışları Kapat
                    </button>
                </div>
                <div class="grid-kpi mt-md">
                    <div class="stat-card">
                        <span class="stat-label">Toplam Oda</span>
                        <span class="stat-value">${o.toplam ?? 0}</span>
                    </div>
                    <div class="stat-card">
                        <span class="stat-label">Müsait</span>
                        <span class="stat-value">${o.musait ?? 0}</span>
                    </div>
                    <div class="stat-card">
                        <span class="stat-label">Dolu</span>
                        <span class="stat-value">${o.dolu ?? 0}</span>
                    </div>
                    <div class="stat-card">
                        <span class="stat-label">Temizlenecek</span>
                        <span class="stat-value">${o.temizlenecek ?? 0}</span>
                    </div>
                    <div class="stat-card">
                        <span class="stat-label">Bakımda</span>
                        <span class="stat-value">${o.bakimda ?? 0}</span>
                    </div>
                </div>
            </div>
        `;

        document.getElementById('close-overdue-btn').addEventListener('click', async () => {
            try {
                const res = await apiFetch('/api/raporlar/gecikmis-cikislari-kapat', {
                    method: 'POST',
                });
                showToast(`${res.kapatilan_sayisi} gecikmiş çıkış kapatıldı.`, true);
                renderDashboard(container);
            } catch (err) {
                showToast(err.message);
            }
        });
    } catch (err) {
        container.innerHTML = `<div class="error-box">${err.message}</div>`;
    }
}
