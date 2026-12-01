// A `[data-toggle]` button shows or hides the `[data-toggle-content]` inside the same `[data-toggle-root]`.
// Optional `[data-toggle-label]` text switches between "Show" and "Hide".
export function connectToggles(root) {
    root.querySelectorAll('[data-toggle]:not([data-toggle-connected])').forEach((button) => {
        button.dataset.toggleConnected = 'true';

        button.addEventListener('click', () => {
            const scope = button.closest('[data-toggle-root]');
            const content = scope?.querySelector('[data-toggle-content]');
            if (!content) return;

            content.classList.toggle('hidden');

            const label = scope.querySelector('[data-toggle-label]');
            if (label) label.textContent = content.classList.contains('hidden') ? 'Show' : 'Hide';
        });
    });
}
