use kinetix_simulator::live::lab_guard::LabHostGuard;

#[test]
fn lab_guard_accepts_loopback_private_and_docker_lab_hosts() {
    for allowed in [
        "https://localhost:8443",
        "http://127.0.0.1:8080",
        "http://[::1]:8080",
        "https://10.0.0.12:8443",
        "https://172.18.0.5:8443",
        "https://192.168.1.50:8443",
        "https://api.lab.local:8443",
        "wss://edge.internal/ws/v1/events",
        "https://kinetix-api-gateway:8443",
    ] {
        assert!(
            LabHostGuard::validate_url(allowed).is_ok(),
            "expected lab URL '{}' to be allowed",
            allowed
        );
    }
}

#[test]
fn lab_guard_unconditionally_refuses_public_and_production_hosts() {
    for refused in [
        "https://api.kinetix.id",
        "https://kinetix.com/api/v1/orders",
        "wss://edge.kinetix.id/ws/v1/events",
        "https://1.1.1.1:443",
        "http://8.8.8.8:80",
        "ftp://localhost:21",
        "not-a-url",
    ] {
        assert!(
            LabHostGuard::validate_url(refused).is_err(),
            "expected non-lab URL '{}' to be refused",
            refused
        );
    }
}
