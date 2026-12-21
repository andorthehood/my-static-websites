#!/usr/bin/env python3
"""Generate and upload 500-pixel cover images for Polgarand posts."""

from __future__ import annotations

import os
import re
from contextlib import closing
from io import BytesIO
from pathlib import Path

import boto3
from botocore.exceptions import ClientError
from dotenv import load_dotenv
from PIL import Image, ImageOps

SITE_DIR = Path(__file__).resolve().parent.parent
COVER_WIDTH = 500
JPEG_QUALITY = 85
COVER_STEM = re.compile(r"[A-Za-z0-9._+-]+")


def collect_cover_filenames(posts_dir: Path) -> list[str]:
    filenames = set()
    for post in sorted(posts_dir.rglob("*")):
        if not post.is_file() or post.suffix not in {".md", ".html", ".liquid"}:
            continue

        with post.open(encoding="utf-8") as content:
            if content.readline().strip() != "---":
                continue

            for line in content:
                if line.strip() == "---":
                    break
                key, separator, value = line.partition(":")
                if key.strip() != "cover" or not separator:
                    continue

                stem = value.strip()
                if (
                    len(stem) >= 2
                    and stem[0] in "'\""
                    and stem[-1] == stem[0]
                ):
                    stem = stem[1:-1]
                if not stem:
                    break
                if not COVER_STEM.fullmatch(stem) or stem.lower().endswith((".jpg", ".jpeg")):
                    raise ValueError(f"{post}: cover must be a filename stem: {stem!r}")
                filenames.add(f"{stem}.jpg")
                break

    return sorted(filenames)


def resize_cover(data: bytes) -> bytes:
    with Image.open(BytesIO(data)) as original:
        image = ImageOps.exif_transpose(original)
        if image.width > COVER_WIDTH:
            height = max(1, round(image.height * COVER_WIDTH / image.width))
            image = image.resize((COVER_WIDTH, height), Image.Resampling.LANCZOS)

        icc_profile = image.info.get("icc_profile")
        if image.mode not in {"RGB", "L"}:
            image = image.convert("RGB")
            icc_profile = None

        output = BytesIO()
        image.save(
            output,
            format="JPEG",
            quality=JPEG_QUALITY,
            optimize=True,
            icc_profile=icc_profile,
        )
        return output.getvalue()


def cover_metadata(etag: str) -> dict[str, str]:
    return {
        "source-etag": etag.strip('"'),
        "width": str(COVER_WIDTH),
        "jpeg-quality": str(JPEG_QUALITY),
    }


def sync_cover(client, bucket: str, filename: str) -> bool:
    source_key = f"images/{filename}"
    cover_key = f"covers/{filename}"
    source = client.head_object(Bucket=bucket, Key=source_key)
    expected_metadata = cover_metadata(source["ETag"])

    try:
        existing = client.head_object(Bucket=bucket, Key=cover_key)
    except ClientError as error:
        if error.response["Error"]["Code"] not in {"404", "NoSuchKey", "NotFound"}:
            raise
    else:
        metadata = existing.get("Metadata", {})
        if all(metadata.get(key) == value for key, value in expected_metadata.items()):
            return False

    source = client.get_object(Bucket=bucket, Key=source_key)
    with closing(source["Body"]) as body:
        thumbnail = resize_cover(body.read())

    client.put_object(
        Bucket=bucket,
        Key=cover_key,
        Body=thumbnail,
        ContentType="image/jpeg",
        CacheControl="public, max-age=86400",
        Metadata=cover_metadata(source["ETag"]),
    )
    return True


def main() -> None:
    load_dotenv(SITE_DIR / ".env")
    names = ("R2_ACCOUNT_ID", "R2_ACCESS_KEY_ID", "R2_SECRET_ACCESS_KEY", "R2_BUCKET_NAME")
    values = {name: os.environ.get(name, "").strip() for name in names}
    missing = [name for name, value in values.items() if not value]
    if missing:
        raise ValueError(f"missing R2 configuration: {', '.join(missing)}")

    client = boto3.client(
        "s3",
        endpoint_url=f"https://{values['R2_ACCOUNT_ID']}.r2.cloudflarestorage.com",
        aws_access_key_id=values["R2_ACCESS_KEY_ID"],
        aws_secret_access_key=values["R2_SECRET_ACCESS_KEY"],
        region_name="auto",
    )
    filenames = collect_cover_filenames(SITE_DIR / "posts")
    uploaded = 0
    for index, filename in enumerate(filenames, start=1):
        changed = sync_cover(client, values["R2_BUCKET_NAME"], filename)
        uploaded += int(changed)
        status = "uploaded" if changed else "already current"
        print(f"[{index}/{len(filenames)}] {status}: {filename}", flush=True)

    print(f"Uploaded {uploaded} covers, skipped {len(filenames) - uploaded} current covers.")


if __name__ == "__main__":
    main()
