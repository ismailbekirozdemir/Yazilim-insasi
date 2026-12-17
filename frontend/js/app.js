import { setUnauthorizedHandler } from './api.js';
import { checkSession, initLoginForm, logout, showAppView, showLoginView } from './auth.js';
import { renderDashboard } from './dashboard.js';
import { renderMusteriler } from './musteriler.js';
import { renderOdalar } from './odalar.js';
import { renderOdemeler } from './odemeler.js';
import { renderRezervasyonlar } from './rezervasyonlar.js';

const SECTIONS = {
    dashboard: { title: 'Özet', render: renderDashboard },
    odalar: { title: 'Odalar', render: renderOdalar },
    musteriler: { title: 'Müşteriler', render: renderMusteriler },
    rezervasyonlar: { title: 'Rezervasyonlar', render: renderRezervasyonlar },
    odemeler: { title: 'Ödemeler', render: renderOdemeler },
};

let currentSection = 'dashboard';

function navigateTo(sectionKey) {
    const section = SECTIONS[sectionKey] || SECTIONS.dashboard;
    currentSection = sectionKey;

    document.querySelectorAll('.nav-btn').forEach((btn) => {
        btn.classList.toggle('active', btn.dataset.section === sectionKey);
    });

    const titleEl = document.getElementById('page-title');
    if (titleEl) titleEl.textContent = section.title;

    const container = document.getElementById('page-content');
    section.render(container);
}

async function bootstrap() {
    setUnauthorizedHandler(() => {
        showLoginView();
    });

    initLoginForm((admin) => {
        showAppView(admin);
        navigateTo('dashboard');
    });

    document.querySelectorAll('.nav-btn').forEach((btn) => {
        btn.addEventListener('click', () => {
            navigateTo(btn.dataset.section);
        });
    });

    document.getElementById('refresh-btn').addEventListener('click', () => {
        navigateTo(currentSection);
    });

    document.getElementById('logout-btn').addEventListener('click', () => {
        logout(() => showLoginView());
    });

    const admin = await checkSession();
    if (admin) {
        showAppView(admin);
        navigateTo('dashboard');
    } else {
        showLoginView();
    }
}

bootstrap();
