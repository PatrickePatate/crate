interface Props {
    error: { status: number; message: string };
}

export default function Error({ error }: Props) {
    return (
        <div className="auth">
            <h1>{error.status}</h1>
            <p className="note">{error.message}</p>
            <a href="/" className="link">
                Retour à la collection
            </a>
        </div>
    );
}
