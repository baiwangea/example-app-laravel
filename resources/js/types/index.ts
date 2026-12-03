export type AuthUser = {
    id: number;
    name: string;
    email: string;
};

export type SharedProps = {
    name: string;
    auth: {
        user: AuthUser | null;
    };
    status?: string | null;
};
