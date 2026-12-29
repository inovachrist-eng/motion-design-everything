# Redesign of the MDE skill: phase 5, the Internet through the MCP

Date: 2026-12-27. Code: `packages/mde-web`. Tools: `apps/mcp-server/src/web-tools.ts`.

| Tool | Role | Before |
| --- | --- | --- |
| `web_search` | Find pages: Wikipedia without a key, the whole web with a Brave key | Nothing |
| `read_webpage` | Read a page as text, in pieces, with its links | Nothing |
| `search_stock_media` | Search for free images, videos and sounds, with thumbnails | Commons images only, downloaded without asking, licence not checked |
| `download_media` | Bring back a file and its licence record | Nothing |
| `capture_webpage` | Photograph a page | Existed; the images and scripts of the page were not checked |

## Security

- **Public machines only.** The name is resolved then checked, and the connection goes to that same address. Each redirection goes through the check again. Ports 80 and 443.
- **Chrome too** goes through a small local relay that applies the same rule to each image and each script.
- **Limited size and duration**, counted after decompression: image 40 MB, video 300 MB, sound 60 MB.
- **Accepted licences**: public domain, CC0, CC BY, CC BY-SA, Pexels. The rest is refused, an unknown licence too. It is read again at the source at the time of the download.
- **Files**: the type is read from the content, the beginning is really decoded, nothing is replaced, and a failure leaves nothing behind.
- **Keys** in the environment variables, sent in a header, only to the site concerned.

## Limits

- Without a Brave key, the search covers only Wikipedia. The Brave and Pexels parts are tested with fake answers, not with a real key.
- Openverse passes on the licence declared by the original site: open the page in case of doubt.
- A site that refuses robots stays closed: nothing is bypassed.
- PDFs are not read.
