// The adventure page: GPS location checks, clue claims, hints on a cooldown, and the
// abandon / force-claim modals. A vanilla port of the Rails app's Stimulus controller.

const MIN_CHECK_INTERVAL_MS = 2000;

const STATUS_STYLES = {
    error: 'bg-red-500/10 ring-red-500/30 text-red-200',
    warning: 'bg-amber-500/10 ring-amber-500/30 text-amber-200',
    success: 'bg-emerald-500/10 ring-emerald-500/30 text-emerald-200',
    info: 'bg-ruby-500/10 ring-ruby-500/30 text-ruby-200',
    warm: 'bg-orange-500/10 ring-orange-500/30 text-orange-200',
    cold: 'bg-sky-500/10 ring-sky-500/30 text-sky-200',
};

const TEMPERATURE_STYLES = { hot: 'success', warm: 'warm', closer: 'warning', cold: 'cold' };

const GEOLOCATION_ERRORS = {
    1: {
        title: 'Location Permission Denied',
        body: 'You denied the request for geolocation.',
        tips: [
            'Enable Location Services/GPS on your device',
            'Move to an area with better GPS signal (outdoors, near a window)',
            'Enable Wi-Fi and cellular network location',
            'On mobile: Check Settings → Privacy → Location Services',
        ],
    },
    2: {
        title: 'Location Unavailable',
        body: 'Location information is unavailable.',
        tips: [
            'Enable Location Services/GPS on your device',
            'Move to an area with better GPS signal',
            'Enable Wi-Fi and cellular network location',
        ],
    },
    3: {
        title: 'Location Request Timed Out',
        body: 'The location request took too long.',
        tips: [
            'Move to an open area with a clear view of the sky',
            'Wait a few seconds and try again',
            'Ensure Wi-Fi or cellular data is enabled',
        ],
    },
};

export function connectAdventure(root) {
    const element = root.querySelector?.('[data-adventure]') ?? (root.matches?.('[data-adventure]') ? root : null);
    if (!element || element.dataset.adventureConnected) return;
    element.dataset.adventureConnected = 'true';

    new Adventure(element);
}

class Adventure {
    constructor(element) {
        this.element = element;
        this.id = element.dataset.adventureId;
        this.allHints = JSON.parse(element.dataset.allHints || '[]');
        this.revealedHints = JSON.parse(element.dataset.revealedHints || '[]');
        this.lastHintRevealedAt = Number(element.dataset.lastHintRevealedAt || 0);
        this.cooldownMs = Number(element.dataset.cooldownMinutes || 30) * 60 * 1000;

        this.claimToken = null;
        this.isCheckingLocation = false;
        this.lastCheckTime = 0;
        this.cooldownInterval = null;

        element.addEventListener('click', (event) => this.dispatch(event));

        if (this.allHints.length > 0) {
            this.updateHintButton();
            if (this.lastHintRevealedAt) this.startCooldownInterval();
        }
    }

    dispatch(event) {
        const action = event.target.closest('[data-action]')?.dataset.action;
        const handlers = {
            'reveal-hint': () => this.revealHint(),
            'check-location': () => this.checkLocation(),
            claim: () => this.claim(),
            'show-abandon': () => this.show('abandon-modal'),
            'hide-abandon': () => this.hide('abandon-modal'),
            'show-force-claim': () => this.show('force-claim-modal'),
            'hide-force-claim': () => this.hide('force-claim-modal'),
            'force-claim': () => this.forceClaim(),
        };
        handlers[action]?.();
    }

    // --- Hints ---

    async revealHint() {
        const button = this.target('reveal-hint');
        if (!button) return;

        button.disabled = true;
        this.setText('reveal-hint-label', 'Revealing...');

        try {
            const data = await this.post(`/adventures/${this.id}/increment_hint_usage`);
            this.setText('reveal-hint-label', 'Reveal hint');
            button.disabled = false;
            this.handleHint(data);
        } catch {
            this.setText('reveal-hint-label', 'Reveal hint');
            button.disabled = false;
            this.showHintError('Error revealing hint. Please try again.');
        }
    }

    handleHint(data) {
        if (data.error) {
            this.hide('cooldown');
            if (data.cooldown_remaining) {
                this.show('cooldown');
                this.updateCooldownTimer(data.cooldown_remaining * 1000);
                this.startCooldownInterval(data.next_hint_available_at);
                this.target('reveal-hint').disabled = true;
            } else {
                this.showHintError(data.error);
            }
            return;
        }

        this.hide('hint-error');

        if (data.revealed_hints) this.revealedHints = data.revealed_hints;

        if (data.hint) {
            this.show('revealed-hints');
            const item = document.createElement('li');
            item.className = 'text-sm text-white/85 p-3 bg-white/5 rounded-lg ring-1 ring-white/10 text-pretty';
            item.textContent = data.hint;
            this.target('hints-list')?.appendChild(item);
        }

        if (data.hints_used !== undefined) {
            this.setText('hints-used', `${data.hints_used} ${data.hints_used === 1 ? 'hint' : 'hints'} used`);
        }

        if (data.next_hint_available_at) {
            this.lastHintRevealedAt = new Date(data.next_hint_available_at).getTime() - this.cooldownMs;
        }

        this.updateHintButton();

        if (data.hint && data.next_hint_available_at) this.startCooldownInterval(data.next_hint_available_at);
    }

    showHintError(message) {
        this.setText('hint-error-text', message);
        this.show('hint-error');
    }

    updateHintButton() {
        const button = this.target('reveal-hint');
        if (!button) return;

        if (this.revealedHints.length >= this.allHints.length) {
            button.disabled = true;
            this.setText('reveal-hint-label', 'All Hints Revealed');
            this.hide('cooldown');
            this.clearCooldownInterval();
            return;
        }

        this.checkCooldown();
    }

    checkCooldown() {
        if (this.revealedHints.length >= this.allHints.length) {
            this.hide('cooldown');
            return;
        }
        if (!this.lastHintRevealedAt) return;

        const remaining = this.cooldownMs - (Date.now() - this.lastHintRevealedAt);
        const button = this.target('reveal-hint');

        if (remaining > 0) {
            if (button) button.disabled = true;
            this.show('cooldown');
            this.updateCooldownTimer(remaining);
        } else {
            if (button) button.disabled = false;
            this.hide('cooldown');
            this.clearCooldownInterval();
        }
    }

    updateCooldownTimer(remainingMs) {
        const hours = Math.floor(remainingMs / 3600000);
        const minutes = Math.floor((remainingMs % 3600000) / 60000);
        const seconds = Math.floor((remainingMs % 60000) / 1000);

        const text = hours > 0 ? `${hours}h ${minutes}m ${seconds}s` : minutes > 0 ? `${minutes}m ${seconds}s` : `${seconds}s`;
        this.setText('cooldown-timer', text);
    }

    startCooldownInterval(nextHintAvailableAt = null) {
        this.clearCooldownInterval();
        this.cooldownInterval = setInterval(() => {
            if (nextHintAvailableAt) {
                const remaining = new Date(nextHintAvailableAt).getTime() - Date.now();
                if (remaining > 0) this.updateCooldownTimer(remaining);
                else this.clearCooldownInterval();
            }
            this.checkCooldown();
        }, 1000);
    }

    clearCooldownInterval() {
        clearInterval(this.cooldownInterval);
        this.cooldownInterval = null;
    }

    // --- Location checks ---

    checkLocation() {
        const now = Date.now();
        if (this.isCheckingLocation) return;

        if (now - this.lastCheckTime < MIN_CHECK_INTERVAL_MS) {
            const remaining = Math.ceil((MIN_CHECK_INTERVAL_MS - (now - this.lastCheckTime)) / 1000);
            this.showStatus(`Please wait ${remaining} second${remaining !== 1 ? 's' : ''} before checking again.`, 'warning');
            return;
        }

        if (!navigator.geolocation) {
            this.showStatus('Geolocation is not supported by your browser.', 'error');
            return;
        }

        this.isCheckingLocation = true;
        this.lastCheckTime = now;
        this.setCheckButton(true, 'Checking...');
        this.hide('location-status');

        this.locate(true);
    }

    locate(highAccuracy) {
        navigator.geolocation.getCurrentPosition(
            async (position) => {
                this.isCheckingLocation = false;
                this.setCheckButton(false);

                try {
                    const data = await this.post(`/adventures/${this.id}/check_location`, {
                        latitude: position.coords.latitude,
                        longitude: position.coords.longitude,
                        accuracy: position.coords.accuracy,
                    });
                    this.handleLocation(data);
                } catch {
                    this.showStatus('Error checking location. Please try again.', 'error');
                }
            },
            (error) => {
                if (error.code === error.TIMEOUT && highAccuracy) {
                    this.showStatus('High accuracy GPS timed out. Trying with standard accuracy...', 'warning');
                    this.locate(false);
                    return;
                }

                this.isCheckingLocation = false;
                this.setCheckButton(false);
                this.showGeolocationError(error);
            },
            {
                enableHighAccuracy: highAccuracy,
                timeout: highAccuracy ? 15000 : 30000,
                maximumAge: highAccuracy ? 0 : 60000,
            },
        );
    }

    handleLocation(data) {
        if (data.error) {
            this.showStatus(`Error: ${data.error}`, 'error');
            return;
        }

        if (data.user_location && data.clue_location) this.showDebug(data);

        this.claimToken = data.can_claim ? data.claim_token : null;
        if (this.claimToken) this.show('claim-section');
        else this.hide('claim-section');

        const fallback = data.can_claim ? "You're close enough to claim this clue!" : "You're not close enough yet. Keep searching!";
        const level = data.temperature?.level || (data.can_claim ? 'hot' : 'cold');
        this.showStatus(data.temperature?.message || fallback, TEMPERATURE_STYLES[level] || 'info');
    }

    showDebug(data) {
        const content = this.target('debug-content');
        if (!content) return;

        const rows = [
            ['Your Location', `${data.user_location.lat.toFixed(6)}, ${data.user_location.long.toFixed(6)}`],
            ['Clue Location', `${data.clue_location.lat.toFixed(6)}, ${data.clue_location.long.toFixed(6)}`],
            ['Distance', `${data.distance} meters`],
            ...(data.user_accuracy ? [['GPS Accuracy', `±${data.user_accuracy.toFixed(2)} meters`]] : []),
            ['Unlock Radius', `${data.unlock_radius} meters`],
        ];

        content.replaceChildren(
            ...rows.map(([label, value]) => {
                const row = document.createElement('div');
                const strong = document.createElement('strong');
                strong.textContent = `${label}: `;
                row.append(strong, value);
                return row;
            }),
        );
        this.show('debug');
    }

    showGeolocationError(error) {
        const info = GEOLOCATION_ERRORS[error.code] || {
            title: 'Unknown Location Error',
            body: 'An unexpected error occurred while trying to get your location.',
            tips: ['Refresh the page', 'Check your browser and device location settings'],
        };

        const box = document.createElement('div');
        box.className = `p-4 ring-1 rounded-lg ${STATUS_STYLES.error}`;
        const title = document.createElement('p');
        title.className = 'font-semibold mb-2';
        title.textContent = info.title;
        const body = document.createElement('p');
        body.className = 'text-sm mb-2';
        body.textContent = info.body;
        const tips = document.createElement('ul');
        tips.className = 'text-sm list-disc pl-5 space-y-1';
        info.tips.forEach((tip) => {
            const item = document.createElement('li');
            item.textContent = tip;
            tips.appendChild(item);
        });
        box.append(title, body, tips);

        const status = this.target('location-status');
        status?.replaceChildren(box);
        this.show('location-status');
    }

    // --- Claims ---

    async claim() {
        const button = this.target('claim');
        if (!button) return;

        if (!this.claimToken) {
            this.showStatus('No valid claim token. Please check your location again.', 'error');
            return;
        }

        button.disabled = true;
        this.setText('claim-label', 'Claiming...');

        try {
            const data = await this.post(`/adventures/${this.id}/claim_clue`, { claim_token: this.claimToken });
            if (data.error) {
                this.showStatus(`Error: ${data.error}`, 'error');
                button.disabled = false;
                this.setText('claim-label', 'Claim the clue');
                return;
            }
            window.location.reload();
        } catch {
            button.disabled = false;
            this.setText('claim-label', 'Claim the clue');
            this.showStatus('Error claiming clue. Please try again.', 'error');
        }
    }

    async forceClaim() {
        this.hide('force-claim-modal');

        const button = this.target('force-claim');
        if (!button) return;

        button.disabled = true;
        button.textContent = 'Force Claiming...';

        try {
            const data = await this.post(`/adventures/${this.id}/force_claim`);
            if (data.error) {
                this.showStatus(`Error: ${data.error}`, 'error');
                button.disabled = false;
                button.textContent = 'Force Claim';
                return;
            }
            window.location.reload();
        } catch (error) {
            button.disabled = false;
            button.textContent = 'Force Claim';
            this.showStatus(`Error force claiming clue: ${error.message}`, 'error');
        }
    }

    // --- Helpers ---

    async post(url, body = null) {
        const response = await fetch(url, {
            method: 'POST',
            headers: {
                Accept: 'application/json',
                'Content-Type': 'application/json',
                'X-CSRF-TOKEN': document.querySelector('meta[name="csrf-token"]')?.content ?? '',
            },
            body: JSON.stringify(body ?? {}),
        });
        return response.json();
    }

    showStatus(message, type = 'info') {
        const status = this.target('location-status');
        if (!status) return;

        const box = document.createElement('div');
        box.className = `p-3 ring-1 rounded-lg ${STATUS_STYLES[type] || STATUS_STYLES.info}`;
        const text = document.createElement('p');
        text.className = 'font-semibold text-sm';
        text.textContent = message;
        box.appendChild(text);

        status.replaceChildren(box);
        this.show('location-status');
    }

    setCheckButton(loading, text = "Check if I'm close") {
        const button = this.target('check-location');
        if (button) button.disabled = loading;
        this.setText('check-location-label', text);
    }

    target(name) {
        return this.element.querySelector(`[data-target="${name}"]`);
    }

    setText(name, text) {
        const target = this.target(name);
        if (target) target.textContent = text;
    }

    show(name) {
        this.target(name)?.classList.remove('hidden');
    }

    hide(name) {
        this.target(name)?.classList.add('hidden');
    }
}
