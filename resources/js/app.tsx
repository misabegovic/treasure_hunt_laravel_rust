import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { echo } from '@inertiajs/react/echo';
import { configureEcho } from '@laravel/echo-react';

// Live props (leaderboard, team progress, teammates' claims) need a Reverb server...
const live = Boolean(import.meta.env.VITE_REVERB_APP_KEY);

if (live && typeof window !== 'undefined') {
    configureEcho({
        broadcaster: 'reverb',
        namespace: false,
    });
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#E30818',
    },
    live: live ? echo() : undefined,
});

if (typeof window !== 'undefined' && 'serviceWorker' in navigator && import.meta.env.PROD) {
    void navigator.serviceWorker.register('/service-worker.js', { scope: '/' });
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
