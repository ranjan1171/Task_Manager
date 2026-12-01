interface LoginPanelProps {
  email: string;
  password: string;
  challenge: string;
  code: string;
  busy: boolean;
  onEmailChange: (value: string) => void;
  onPasswordChange: (value: string) => void;
  onCodeChange: (value: string) => void;
  onStartLogin: () => void;
  onGetCode: () => void;
  onVerifyLogin: () => void;
}

export function LoginPanel({
  email,
  password,
  challenge,
  code,
  busy,
  onEmailChange,
  onPasswordChange,
  onCodeChange,
  onStartLogin,
  onGetCode,
  onVerifyLogin,
}: LoginPanelProps) {
  return (
    <section className="panel narrow">
      <h2>Sign in</h2>
      <p className="muted">
        Demo users are created using the seed button (
        <code>admin@example.com</code> or <code>jamesbond@example.com</code>).
      </p>

      <label>
        Email
        <input
          type="email"
          value={email}
          onChange={(e) => onEmailChange(e.target.value)}
          disabled={busy}
        />
      </label>

      <label>
        Password
        <input
          type="password"
          value={password}
          onChange={(e) => onPasswordChange(e.target.value)}
          disabled={busy}
        />
      </label>

      <button onClick={onStartLogin} disabled={busy || !email.trim() || !password}>
        Continue to 2FA
      </button>

      {challenge && (
        <div className="challenge">
          <h3>Verify your email</h3>
          <p className="muted">
            Challenge ID: <code>{challenge}</code>. In development, retrieve the
            6-digit code from the email log.
          </p>
          <button
            type="button"
            className="secondary"
            onClick={onGetCode}
            disabled={busy}
          >
            Get development code
          </button>

          <label>
            6-digit verification code
            <input
              value={code}
              maxLength={6}
              onChange={(e) => onCodeChange(e.target.value)}
              placeholder="123456"
              disabled={busy}
            />
          </label>

          <button
            onClick={onVerifyLogin}
            disabled={busy || code.trim().length !== 6}
          >
            Verify and sign in
          </button>
        </div>
      )}
    </section>
  );
}
