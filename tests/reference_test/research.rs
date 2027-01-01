//! Dreams, MCP Tunnels, Skills, Files and Models.

use crate::harness::{check, check_sent, typed};
use threatflux_anthropic_sdk::models::{
    file::FileUploadRequest,
    skill::{CurrentSkillCreateRequest, CurrentSkillVersionCreateRequest, SkillFileUpload},
};

#[tokio::test]
async fn dreams() {
    check("dreams.create", |c, body| async move {
        c.dreams().create(typed(body), None).await
    })
    .await;
    check("dreams.retrieve", |c, _| async move {
        c.dreams().get("dream_id", None).await
    })
    .await;
    check("dreams.list", |c, _| async move {
        c.dreams().list(None, None).await
    })
    .await;
    check("dreams.archive", |c, _| async move {
        c.dreams().archive("dream_id", None).await
    })
    .await;
    check("dreams.cancel", |c, _| async move {
        c.dreams().cancel("dream_id", None).await
    })
    .await;
}

#[tokio::test]
async fn tunnels() {
    check("tunnels.create", |c, body| async move {
        c.tunnels().create(typed(body), None).await
    })
    .await;
    check("tunnels.retrieve", |c, _| async move {
        c.tunnels().get("tunnel_id", None).await
    })
    .await;
    check("tunnels.list", |c, _| async move {
        c.tunnels().list(None, None).await
    })
    .await;
    check("tunnels.archive", |c, _| async move {
        c.tunnels().archive("tunnel_id", None).await
    })
    .await;
    check("tunnels.reveal_token", |c, _| async move {
        c.tunnels().reveal_token("tunnel_id", None).await
    })
    .await;
    check("tunnels.rotate_token", |c, body| async move {
        c.tunnels()
            .rotate_token("tunnel_id", typed(body), None)
            .await
    })
    .await;
}

#[tokio::test]
async fn tunnels_certificates() {
    check("tunnels.certificates.create", |c, body| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .create(typed(body), None)
            .await
    })
    .await;
    check("tunnels.certificates.retrieve", |c, _| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .get("certificate_id", None)
            .await
    })
    .await;
    check("tunnels.certificates.list", |c, _| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .list(None, None, None)
            .await
    })
    .await;
    check("tunnels.certificates.archive", |c, _| async move {
        c.tunnels()
            .certificates("tunnel_id")
            .archive("certificate_id", None)
            .await
    })
    .await;
}

fn skill_file() -> SkillFileUpload {
    SkillFileUpload::new("notes/SKILL.md", b"# Notes".to_vec(), "text/markdown")
}

#[tokio::test]
async fn skills() {
    check("skills.create", |c, _| async move {
        let request = CurrentSkillCreateRequest::new().add_file(skill_file());
        c.skills_current().create(request, None).await
    })
    .await;
    check("skills.retrieve", |c, _| async move {
        c.skills_current().get("skill_id", None).await
    })
    .await;
    check("skills.list", |c, _| async move {
        c.skills_current().list(None, None).await
    })
    .await;
    check("skills.delete", |c, _| async move {
        c.skills_current().delete("skill_id", None).await
    })
    .await;
}

#[tokio::test]
async fn skill_versions() {
    check("skills.versions.create", |c, _| async move {
        let request = CurrentSkillVersionCreateRequest::new().add_file(skill_file());
        c.skills_current()
            .create_version("skill_id", request, None)
            .await
    })
    .await;
    check("skills.versions.retrieve", |c, _| async move {
        c.skills_current()
            .get_version("skill_id", "version", None)
            .await
    })
    .await;
    check("skills.versions.list", |c, _| async move {
        c.skills_current()
            .list_versions("skill_id", None, None)
            .await
    })
    .await;
    check("skills.versions.delete", |c, _| async move {
        c.skills_current()
            .delete_version("skill_id", "version", None)
            .await
    })
    .await;
    let archive = check_sent("skills.versions.download", b"PK", |c| async move {
        c.skills_current()
            .download_version("skill_id", "version", None)
            .await
    })
    .await;
    assert_eq!(archive, b"PK");
}

#[tokio::test]
async fn files() {
    check("files.upload", |c, _| async move {
        let request = FileUploadRequest::new(b"%PDF".to_vec(), "document.pdf", "application/pdf");
        c.files().upload(request, None).await
    })
    .await;
    check("files.retrieve_metadata", |c, _| async move {
        c.files().get("file_id", None).await
    })
    .await;
    check("files.list", |c, _| async move {
        c.files().list(None, None).await
    })
    .await;
    check_sent("files.delete", b"{}", |c| async move {
        c.files().delete("file_id", None).await
    })
    .await;
    let content = check_sent("files.download", b"%PDF", |c| async move {
        c.files().download("file_id", None).await
    })
    .await;
    assert_eq!(content, b"%PDF");
}

#[tokio::test]
async fn models() {
    check("models.retrieve", |c, _| async move {
        c.models().get("model_id", None).await
    })
    .await;
    check("models.list", |c, _| async move {
        c.models().list(None, None).await
    })
    .await;
}
