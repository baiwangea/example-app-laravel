import { Form, usePage } from '@inertiajs/react';

import type { SharedProps } from '../types';

interface Props {
    name: string;
}

export default function Dashboard({ name }: Props) {
    const { auth } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-screen flex-col bg-white text-[#706f6c]">
            <header className="flex items-center justify-between border-b border-[#e3e3e0] px-6 py-4">
                <p className="text-sm font-medium text-[#1b1b18]">{auth.user?.email}</p>
                <Form action="/logout" method="post">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            className="text-sm underline decoration-[#1b1b18]/20 underline-offset-4 transition hover:decoration-[#1b1b18]/50 disabled:opacity-50"
                        >
                            Log out
                        </button>
                    )}
                </Form>
            </header>

            <main className="flex flex-1 items-center justify-center px-6">
                <div>
                    <h1 className="font-serif text-4xl text-[#1b1b18]">Welcome, {name}</h1>
                    <p className="mt-3 text-sm">You are signed in.</p>
                </div>
            </main>
        </div>
    );
}
