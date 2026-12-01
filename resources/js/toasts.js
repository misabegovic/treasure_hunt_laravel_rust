// Flash messages slide in, then dismiss themselves after `data-toast-delay` ms or on click.
export function connectToasts(root) {
    root.querySelectorAll('[data-toast]:not([data-toast-connected])').forEach((toast) => {
        toast.dataset.toastConnected = 'true';

        const dismiss = () => {
            toast.classList.remove('toast-visible');
            toast.addEventListener('transitionend', () => toast.remove(), { once: true });
            setTimeout(() => toast.remove(), 300);
        };

        requestAnimationFrame(() => toast.classList.add('toast-visible'));
        toast.addEventListener('click', dismiss);
        setTimeout(dismiss, Number(toast.dataset.toastDelay || 4000));
    });
}
