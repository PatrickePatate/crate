import { Form, Head } from '@inertiajs/react';

import { Vinyl } from '../../components/ui';

export default function Register({ code }: { code: string }) {
    return (
        <div className="auth-wrap">
            <Head title="Créer mon compte" />
            <Form action={`/register/${code}`} method="post" className="auth">
                {({ errors, processing }) => (
                    <>
                        <span className="brand">
                            <Vinyl size={30} />
                            Crate
                        </span>
                        <p className="lead">Tu as été invité : crée ton compte pour ranger ta collection.</p>
                        <label>
                            Nom
                            <input name="name" autoComplete="name" required autoFocus aria-invalid={!!errors.name} />
                            {errors.name && <span className="error">{errors.name}</span>}
                        </label>
                        <label>
                            E-mail
                            <input name="email" type="email" autoComplete="username" required aria-invalid={!!errors.email} />
                            {errors.email && <span className="error">{errors.email}</span>}
                        </label>
                        <label>
                            Mot de passe
                            <input name="password" type="password" autoComplete="new-password" required aria-invalid={!!errors.password} />
                            {errors.password && <span className="error">{errors.password}</span>}
                        </label>
                        <label>
                            Confirmation
                            <input name="password_confirmation" type="password" autoComplete="new-password" required />
                        </label>
                        <button className="lg block" disabled={processing}>
                            {processing && <span className="spinner" />}
                            {processing ? 'Création…' : 'Créer mon compte'}
                        </button>
                        <p className="note foot">
                            Déjà un compte ? <a href="/login">Se connecter</a>
                        </p>
                    </>
                )}
            </Form>
        </div>
    );
}
