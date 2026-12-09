import { Vinyl } from '../components/ui';

interface Props {
    error: { status: number; message: string };
}

export default function Error({ error }: Props) {
    return (
        <div className="auth-wrap">
            <div className="auth auth-err">
                <span className="brand">
                    <Vinyl size={26} />
                    Crate
                </span>
                <h1>{error.status}</h1>
                <p className="note">{error.message}</p>
                <a href="/" className="btn secondary">
                    Retour à la collection
                </a>
            </div>
        </div>
    );
}
