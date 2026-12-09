import { Form, Head } from '@inertiajs/react';

import { Vinyl } from '../../components/ui';

export default function Login() {
    return (
        <div className="auth-wrap">
            <Head title="Connexion" />
            <Form action="/login" method="post" className="auth">
                {({ errors, processing }) => (
                    <>
                        <span className="brand">
                            <Vinyl size={30} />
                            Crate
                        </span>
                        <p className="lead">Ta collection de vinyles, à portée de main.</p>
                        <label>
                            E-mail
                            <input name="email" type="email" autoComplete="username" required autoFocus aria-invalid={!!errors.email} />
                        </label>
                        <label>
                            Mot de passe
                            <input name="password" type="password" autoComplete="current-password" required aria-invalid={!!errors.password} />
                        </label>
                        <label className="check">
                            <input name="remember" type="checkbox" value="true" /> Rester connecté
                        </label>
                        {(errors.email || errors.password) && <p className="alert" role="alert">{errors.email ?? errors.password}</p>}
                        <button className="lg block" disabled={processing}>
                            {processing && <span className="spinner" />}
                            {processing ? 'Connexion…' : 'Ouvrir ma collection'}
                        </button>
                        <p className="note foot">Pas de compte ? Demande une invitation à un ami.</p>
                    </>
                )}
            </Form>
        </div>
    );
}
