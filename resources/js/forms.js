// `data-confirm` on a form asks before submitting; `data-copy` on a button copies its value.
export function connectForms(root) {
    root.querySelectorAll('form[data-confirm]:not([data-confirm-connected])').forEach((form) => {
        form.dataset.confirmConnected = 'true';
        form.addEventListener('submit', (event) => {
            if (!window.confirm(form.dataset.confirm)) event.preventDefault();
        });
    });

    root.querySelectorAll('[data-copy]:not([data-copy-connected])').forEach((button) => {
        button.dataset.copyConnected = 'true';
        button.addEventListener('click', async () => {
            await navigator.clipboard?.writeText(button.dataset.copy);
            const label = button.textContent;
            button.textContent = 'Copied';
            setTimeout(() => (button.textContent = label), 1500);
        });
    });
}
