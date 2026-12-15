mod support;

use httpmock::{Method::POST, MockServer};
use serde_json::json;

#[test]
fn media_flags_are_opt_in_and_checked_before_sending() {
    let api = MockServer::start();
    let temp = tempfile::tempdir().unwrap();
    api.mock(|when, then| {
        when.method(POST).path("/instance/session");
        then.status(200)
            .json_body(json!({"session_id":"s1","status":"active","ws":"ws://127.0.0.1:1"}));
    });
    for (flags, body) in [
        (vec![], json!({"browser_mode":"normal"})),
        (
            vec!["--fake-media-devices"],
            json!({"browser_mode":"normal","fake_media_devices":true}),
        ),
        (
            vec!["--chrome-arg=--use-fake-device-for-media-stream"],
            json!({"browser_mode":"normal","chrome_args":["--use-fake-device-for-media-stream"]}),
        ),
    ] {
        let mut create = api.mock(|when, then| {
            when.method(POST).path("/instance/v2").json_body(body);
            then.status(202).json_body(json!({"session_id":"s1"}));
        });
        let mut args = vec!["session", "create"];
        args.extend(flags);
        let data = support::data(support::cli(&api.base_url(), temp.path(), &args));
        assert_eq!(data["session_id"], "s1");
        create.assert_hits(1);
        create.delete();
    }
    let unexpected = api.mock(|when, then| {
        when.method(POST);
        then.status(400);
    });
    for flags in [
        vec!["--fake-media-devices", "--browser-mode", "light"],
        vec!["--chrome-arg=--use-fake-ui-for-media-stream"],
        vec!["--chrome-arg=--use-fake-device-for-media-stream=deny"],
    ] {
        let mut args = vec!["session", "create"];
        args.extend(flags);
        assert!(
            !support::cli(&api.base_url(), temp.path(), &args)
                .status
                .success()
        );
    }
    unexpected.assert_hits(0);
}
