FROM node:20-bookworm-slim

WORKDIR /app

COPY package.json /app/
RUN npm install --omit=dev

COPY . /app

ENTRYPOINT []
CMD ["node", "--import", "tsx", "main.ts", "/work", "--glob", "**/*.{ts,tsx}"]
