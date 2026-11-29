/* Electron shell for the static Next.js export. The app is a PWA, so it is served over
 * http://127.0.0.1 instead of file://: that keeps the service worker, routing and localStorage
 * working exactly as they do in the browser. No extra runtime dependency is used. */

const { app, BrowserWindow, shell } = require("electron");
const http = require("http");
const fs = require("fs");
const path = require("path");

const OUT = path.join(__dirname, "..", "out");
const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".webmanifest": "application/manifest+json",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".gif": "image/gif",
  ".ico": "image/x-icon",
  ".woff2": "font/woff2",
  ".mp4": "video/mp4",
  ".mp3": "audio/mpeg",
  ".md": "text/plain; charset=utf-8",
  ".txt": "text/plain; charset=utf-8",
};

let server;

function createServer() {
  return http.createServer((req, res) => {
    let pathname;
    try {
      pathname = decodeURIComponent(new URL(req.url, "http://localhost").pathname);
    } catch {
      res.writeHead(400).end();
      return;
    }
    let file = path.resolve(OUT, "." + pathname);
    if (file !== OUT && !file.startsWith(OUT + path.sep)) {
      res.writeHead(403).end();
      return;
    }
    if (pathname === "/" || pathname.endsWith("/")) file = path.join(file, "index.html");
    if (!fs.existsSync(file) || fs.statSync(file).isDirectory()) {
      /* the studio route is the SPA fallback for deep links */
      file = path.join(OUT, "studio", "index.html");
    }
    if (!fs.existsSync(file)) {
      res.writeHead(404).end();
      return;
    }
    fs.readFile(file, (error, data) => {
      if (error) {
        res.writeHead(500).end();
        return;
      }
      res.writeHead(200, { "Content-Type": MIME[path.extname(file).toLowerCase()] || "application/octet-stream" });
      res.end(data);
    });
  });
}

app.whenReady().then(() => {
  server = createServer();
  server.listen(0, "127.0.0.1", () => {
    const port = server.address().port;
    const win = new BrowserWindow({
      width: 1280,
      height: 860,
      title: "M3E Canvas",
      webPreferences: { nodeIntegration: false, contextIsolation: true },
    });
    win.loadURL(`http://127.0.0.1:${port}/`);
    win.webContents.setWindowOpenHandler(({ url }) => {
      shell.openExternal(url);
      return { action: "deny" };
    });
  });
});

app.on("window-all-closed", () => {
  if (process.platform !== "darwin") app.quit();
});
app.on("before-quit", () => server && server.close());
