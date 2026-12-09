import { Form, Head } from '@inertiajs/react';

export default function Login() {
    return (
        <Form action="/login" method="post" className="auth">
            {({ errors, processing }) => (
                <>
                    <Head title="Connexion" />
                    <h1>Crate</h1>
                    <label>
                        E-mail
                        <input name="email" type="email" autoComplete="username" required autoFocus />
                    </label>
                    <label>
                        Mot de passe
                        <input name="password" type="password" autoComplete="current-password" required />
                    </label>
                    <label style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                        <input name="remember" type="checkbox" value="true" /> Rester connecté
                    </label>
                    {(errors.email || errors.password) && <p className="error">{errors.email ?? errors.password}</p>}
                    <button disabled={processing}>Ouvrir ma collection</button>
                    <p className="note">Pas de compte ? Demande une invitation à un ami.</p>
                </>
            )}
        </Form>
    );
}
