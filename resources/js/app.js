import '../css/app.css';
import htmx from 'htmx.org';

import { connectAdventure } from './adventure';
import { connectForms } from './forms';
import { connectToasts } from './toasts';
import { connectToggles } from './toggles';

window.htmx = htmx;

// Send the CSRF token with every HTMX request...
document.addEventListener('htmx:configRequest', (event) => {
    event.detail.headers['X-CSRF-TOKEN'] = document.querySelector('meta[name="csrf-token"]')?.content ?? '';
});

const connect = (root) => {
    connectToasts(root);
    connectToggles(root);
    connectAdventure(root);
    connectForms(root);
};

document.addEventListener('DOMContentLoaded', () => connect(document));
document.addEventListener('htmx:load', (event) => connect(event.detail.elt));
