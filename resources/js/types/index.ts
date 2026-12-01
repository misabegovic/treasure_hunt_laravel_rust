export interface Conference {
    name: string;
    short_name: string;
    city: string;
    dates: string;
    theme_color: string;
    logo: string;
    website_url: string;
    contact_email: string;
}

export interface AuthUser {
    id: number;
    name: string;
    email: string;
    admin: boolean;
}

export interface SharedProps {
    auth: {
        user: AuthUser | null;
        team: { id: number; name: string } | null;
    };
    conference: Conference;
    status: string | null;
    [key: string]: unknown;
}

export interface Progress {
    solved: number;
    total: number;
    pct: number;
    ticks: number[];
}

export type Difficulty = 'easy' | 'moderate' | 'medium' | 'challenging' | 'hard';
export type HuntStatus = 'draft' | 'approved' | 'archived';
export type HuntType = 'for_fun' | 'reward';

export interface Choice {
    value: string;
    label: string;
}

export interface Hunt {
    id: number;
    name: string;
    description: string | null;
    status: HuntStatus;
    difficulty: Difficulty;
    hunt_type: HuntType;
    language: string;
    estimated_duration_min: number | null;
    completion_message: string | null;
    treasure_location: string | null;
    treasure_access_code: string | null;
    treasure_hint: string | null;
    treasure_image_path: string | null;
    treasure_claimed_at: string | null;
    treasure_claimed_by: string | null;
    tags: string[];
    created_at: string;
    updated_at: string;
}

export interface Location {
    id: number;
    name: string;
    city: string;
    country: string;
    lat: number;
    long: number;
    description: string | null;
    reasoning: string | null;
    difficulty: Difficulty;
    unlock_radius: number | null;
    tags: string[];
    created_at: string;
    updated_at: string;
}

export interface Clue {
    id: number;
    hunt_id: number;
    location_id: number;
    title: string | null;
    riddle: string | null;
    description: string | null;
    reasoning: string | null;
    fun_fact: string | null;
    difficulty: Difficulty;
    hints: string[];
    created_at: string;
    updated_at: string;
    hunt?: Hunt;
    location?: Location;
}
