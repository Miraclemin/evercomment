use evercomment::ai::router::AiRequest;

#[test]
fn request_with_text_only_has_no_images() {
    let req = AiRequest {
        question: "what is this?".into(),
        context_text: Some("some context".into()),
        images_b64: vec![],
    };
    assert!(req.images_b64.is_empty());
    assert!(req.context_text.is_some());
}

#[test]
fn request_with_images_has_no_text_context() {
    let req = AiRequest {
        question: "describe these".into(),
        context_text: None,
        images_b64: vec!["abc123".into()],
    };
    assert_eq!(req.images_b64.len(), 1);
    assert!(req.context_text.is_none());
}
