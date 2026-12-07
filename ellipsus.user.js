// ==UserScript==
// @name        Ellipsus Data Extractor
// @namespace   Violentmonkey Scripts
// @icon
// @version     1.0.0
//
// @match       *://write.ellipsus.com/*
// @grant       GM.xmlHttpRequest
// @connect     127.0.0.1
// @run-at      document-idle
// @inject-into page
// @noframes
//
// @author      Khloe Camargo <khloe@khloe.dev.br>
// @description Extracts data about the current ellipsus document and posts it to a local daemon.
// ==/UserScript==

const ELLIPSUS_UPDATE_INTERVAL = 15000;
const YJS_IMPORT = import('https://cdn.jsdelivr.net/npm/yjs@13.6.33/+esm');
const TAB_ID = crypto.randomUUID();

let lastFocused = document.hasFocus() ? Date.now() : 0;
let timer = null;
let updating = false;

window.addEventListener("focus", () => {
  lastFocused = Date.now();
  updateAndSchedule();
});

async function getUserSpaceUpdates() {
  const databases = await indexedDB.databases();
  const userDb = databases.find(db => db.name.startsWith("user:"));

  if (!userDb) {
    throw new Error("Ellipsus user database not found!");
  }

  return new Promise((resolve, reject) => {
    let dbRequest = indexedDB.open(userDb.name);
    dbRequest.onsuccess = (event) => {
      const db = event.target.result;
      try {
        const transaction = db.transaction("yjs", "readonly");
        const objectStore = transaction.objectStore("yjs");
        const cursorRequest = objectStore.openCursor();

        const userSpaceUpdates = [];

        cursorRequest.onsuccess = (event) => {
          const cursor = event.target.result;

          if (!cursor) {
            return;
          }

          if (cursor.key[1].startsWith("user-space:") && (cursor.key[2] == "full" || cursor.key[2] == "incremental")) {
            userSpaceUpdates.push(cursor.value.binary);
          }

          cursor.continue();
        };

        transaction.oncomplete = () => {
          db.close();
          resolve(userSpaceUpdates);
        };

        transaction.onabort = () => {
          db.close();
          reject(transaction.error ?? new Error("Transaction aborted"));
        };
      } catch (error) {
        db.close();
        reject(error);
      }
    }
    dbRequest.onerror = () => reject(dbRequest.error);
  });
}

async function parseUserSpaceUpdates() {
  const Y = await YJS_IMPORT;

  const updates = await getUserSpaceUpdates();
  const doc = new Y.Doc();

  try {
    for (const update of updates) {
      Y.applyUpdate(doc, update);
    }

    const folderEvents = doc.getArray("folderEvents").toArray();
    const folders = new Map();
    const documents = new Map();

    for (const folderEvent of folderEvents) {
      if (folderEvent.type === "nodeMoved") {
        if (folderEvent.payload.parent.type === "folder") {
          documents.set(folderEvent.payload.nodeId, folderEvent.payload.parent.id);
        } else if (folderEvent.payload.parent.type === "root") {
          documents.set(folderEvent.payload.nodeId, null);
        } else {
          console.warn(`Ignoring unrecognized folder event with payload type=${folderEvent.payload.parent.type}`)
        }
      } else if (folderEvent.type === "folderCreated") {
        folders.set(folderEvent.payload.id, folderEvent.payload.name);
      } else {
        console.warn(`Ignoring unrecognized folder event with type=${folderEvent.type}`);
      }
    }

    return { folders, documents };
  } finally {
    doc.destroy();
  }
}

const segmenter = new Intl.Segmenter("en", {
  granularity: "word"
});

function getWordCount() {
  const editor = document.querySelector(".ProseMirror");

  if (!editor)
    return null;

  return [...segmenter.segment(editor.innerText)].filter(segment => segment.isWordLike).length;
}

function getChapterName() {
  const pageTitle = document.title;
  return pageTitle.replace(/ \| Ellipsus$/, "");
}

function getDocumentId() {
  const pathname = document.location.pathname;

  if (!pathname.startsWith("/edit/")) {
    return null;
  }

  return pathname.replace("/edit/", "");
}

async function getFolderName() {
  const documentId = getDocumentId();
  const spaceUpdates = await parseUserSpaceUpdates();

  if (!spaceUpdates.documents.has(documentId)) {
    return null;
  }

  const folderUuid = spaceUpdates.documents.get(documentId);

  if (folderUuid === null) {
    return null;
  }

  return spaceUpdates.folders.get(folderUuid) ?? null;
}

async function ellipsusUpdateData() {
  const wordCount = getWordCount();
  const chapter = getChapterName();
  const documentId = getDocumentId();

  if (documentId === null || wordCount === null) {
    return {
      tabId: TAB_ID,
      documentId: null,
      lastFocused
    };
  }

  const folderName = await getFolderName();

  if (getDocumentId() !== documentId) {
    return {
      tabId: TAB_ID,
      documentId: null,
      lastFocused
    }
  }

  return {
    tabId: TAB_ID,
    documentId,
    chapter,
    folderName,
    wordCount,
    lastFocused
  };
}

async function updateAndSchedule() {
  if (updating)
    return;

  clearTimeout(timer);
  updating = true;

  try {
    const data = await ellipsusUpdateData();
    const heartbeatResponse = await GM.xmlHttpRequest({
      method: "POST",
      url: "http://127.0.0.1:6767/heartbeat",
      headers: {
        "Content-Type": "application/json"
      },
      timeout: 5000,
      data: JSON.stringify(data)
    });

    if (heartbeatResponse.status < 200 || heartbeatResponse.status >= 300) {
      console.warn(`Heartbeat rejected by server with status code ${heartbeatResponse.status}`);
    }
  } catch (error) {
    console.error("Ellipsus update failed:", error);
  } finally {
    updating = false;
    timer = setTimeout(updateAndSchedule, ELLIPSUS_UPDATE_INTERVAL);
  }
}

updateAndSchedule();
