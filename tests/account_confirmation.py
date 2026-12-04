"""Run the actual sessionless sign-up branch with lightweight UI stand-ins."""
from pathlib import Path
import subprocess
import tempfile

source = (Path(__file__).resolve().parents[1] / "apps/noor-notes/src/ui/account_settings.rs").read_text()
signup = source.split("fn connect_sign_up(", 1)[1].split("fn connect_google(", 1)[0]
branch = signup.split("None => {", 1)[1].split("\n                    }", 1)[0]
harness = r'''
use std::cell::RefCell;
#[derive(Default)]
struct Label(RefCell<String>);
impl Label {
    fn set_text(&self, text: &str) { self.0.replace(text.to_owned()); }
}
struct Controls { status: Label }
struct User { email: String }
struct Outcome { user: User }
fn set_busy(_: &Controls, _: bool) {}
fn confirmation(returned: &str, submitted: &str) -> String {
    let controls = Controls { status: Label::default() };
    let outcome = Outcome { user: User { email: returned.to_owned() } };
    let email = submitted.to_owned();
    SIGNUP_BRANCH
    controls.status.0.into_inner()
}
#[test]
fn confirmation_email_fallback() {
    for (returned, expected) in [
        ("", "submitted@example.com"),
        (" \t\n", "submitted@example.com"),
        ("returned@example.com", "returned@example.com"),
    ] {
        assert_eq!(confirmation(returned, "submitted@example.com"),
            format!("Confirmation sent to {expected} · Verify the email, then sign in"));
    }
}
'''.replace("SIGNUP_BRANCH", branch)
with tempfile.TemporaryDirectory(prefix="noor-confirmation-") as temp:
    path = Path(temp)
    (path / "check.rs").write_text(harness)
    subprocess.run(["rustc", "--test", str(path / "check.rs"), "-o", str(path / "check")], check=True)
    subprocess.run([str(path / "check"), "--exact", "confirmation_email_fallback"], check=True)
