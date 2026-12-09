import { Form, Head } from '@inertiajs/react';

export default function Register({ code }: { code: string }) {
    return (
        <Form action={`/register/${code}`} method="post" className="auth">
            {({ errors, processing }) => (
                <>
                    <Head title="Créer mon compte" />
                    <h1>Crate</h1>
                    <p className="note">Tu as été invité : crée ton compte pour ranger ta collection.</p>
                    <label>
                        Nom
                        <input name="name" autoComplete="name" required autoFocus />
                    </label>
                    {errors.name && <p className="error">{errors.name}</p>}
                    <label>
                        E-mail
                        <input name="email" type="email" autoComplete="username" required />
                    </label>
                    {errors.email && <p className="error">{errors.email}</p>}
                    <label>
                        Mot de passe
                        <input name="password" type="password" autoComplete="new-password" required />
                    </label>
                    {errors.password && <p className="error">{errors.password}</p>}
                    <label>
                        Confirmation
                        <input name="password_confirmation" type="password" autoComplete="new-password" required />
                    </label>
                    <button disabled={processing}>Créer mon compte</button>
                </>
            )}
        </Form>
    );
}
