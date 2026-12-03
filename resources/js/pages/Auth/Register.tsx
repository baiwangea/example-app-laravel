import { Form, Link } from '@inertiajs/react';

export default function Register() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#706f6c]">
            <main className="w-full max-w-sm">
                <h1 className="font-serif text-3xl text-[#1b1b18]">Create account</h1>
                <p className="mt-2 text-sm">
                    Already registered?{' '}
                    <Link href="/login" className="underline decoration-[#1b1b18]/20 underline-offset-4 hover:decoration-[#1b1b18]/50">
                        Log in
                    </Link>
                </p>

                <Form action="/register" method="post" className="mt-8 space-y-5">
                    {({ errors, processing }) => (
                        <>
                            <Field id="name" label="Name" type="text" name="name" autoComplete="name" error={errors.name} />
                            <Field
                                id="email"
                                label="Email"
                                type="email"
                                name="email"
                                autoComplete="username"
                                error={errors.email}
                            />
                            <Field
                                id="password"
                                label="Password"
                                type="password"
                                name="password"
                                autoComplete="new-password"
                                error={errors.password}
                            />
                            <Field
                                id="password_confirmation"
                                label="Confirm password"
                                type="password"
                                name="password_confirmation"
                                autoComplete="new-password"
                                error={errors.password_confirmation}
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full bg-[#1b1b18] px-4 py-2.5 text-sm font-medium text-white transition hover:bg-black disabled:opacity-50"
                            >
                                {processing ? 'Creating…' : 'Register'}
                            </button>
                        </>
                    )}
                </Form>
            </main>
        </div>
    );
}

function Field({
    id,
    label,
    type,
    name,
    autoComplete,
    error,
}: {
    id: string;
    label: string;
    type: string;
    name: string;
    autoComplete?: string;
    error?: string;
}) {
    return (
        <div>
            <label htmlFor={id} className="block text-sm font-medium text-[#1b1b18]">
                {label}
            </label>
            <input
                id={id}
                type={type}
                name={name}
                required
                autoComplete={autoComplete}
                className="mt-1.5 w-full border border-[#e3e3e0] bg-white px-3 py-2 text-[#1b1b18] outline-none focus:border-[#1b1b18]"
            />
            {error && <p className="mt-1.5 text-sm text-red-600">{error}</p>}
        </div>
    );
}
