"""Serve byte ranges for seekable video and PDF files on loopback."""

from http import HTTPStatus
from http.server import SimpleHTTPRequestHandler
from pathlib import Path
import os
import re


class MediaRequestHandler(SimpleHTTPRequestHandler):
    def send_head(self):
        self.remaining_bytes = None
        path = Path(self.translate_path(self.path))
        self.serving_media = path.suffix.lower() in (".mp4", ".pdf")
        requested = self.headers.get("Range", "")
        match = re.fullmatch(r"bytes=(\d*)-(\d*)", requested)
        if not self.serving_media or not match or self.headers.get("If-Range"):
            return super().send_head()
        first, last = match.groups()
        if not first and not last:
            return super().send_head()
        try:
            source = path.open("rb")
        except OSError:
            return super().send_head()
        stat = os.fstat(source.fileno())
        size = stat.st_size
        start = int(first) if first else max(0, size - int(last))
        end = min(int(last), size - 1) if first and last else size - 1
        if start > end:
            source.close()
            self.send_response(HTTPStatus.REQUESTED_RANGE_NOT_SATISFIABLE)
            self.send_header("Content-Range", f"bytes */{size}")
            self.send_header("Content-Length", "0")
            self.end_headers()
            return None
        source.seek(start)
        self.remaining_bytes = end - start + 1
        self.send_response(HTTPStatus.PARTIAL_CONTENT)
        self.send_header("Content-Type", self.guess_type(str(path)))
        self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
        self.send_header("Content-Length", str(self.remaining_bytes))
        self.send_header("Last-Modified", self.date_time_string(stat.st_mtime))
        self.end_headers()
        return source

    def end_headers(self):
        if getattr(self, "serving_media", False):
            self.send_header("Accept-Ranges", "bytes")
        super().end_headers()

    def copyfile(self, source, output):
        if self.remaining_bytes is None:
            return super().copyfile(source, output)
        remaining = self.remaining_bytes
        while remaining > 0:
            chunk = source.read(min(65536, remaining))
            if not chunk:
                break
            try:
                output.write(chunk)
            except (BrokenPipeError, ConnectionResetError, ConnectionAbortedError):
                return  # The reader closed the media or requested a different range.
            remaining -= len(chunk)
