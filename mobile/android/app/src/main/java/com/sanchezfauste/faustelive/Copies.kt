package com.sanchezfauste.faustelive

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import java.io.File
import java.io.IOException

/** Copies between the application and the places that the operator chooses. */
class Copies(context: Context) {
    private val resolver = context.contentResolver

    private class Entry(val id: String, val name: String, val isFolder: Boolean)

    /** A name from outside, as one of a file in here. */
    private fun plain(name: String?): String =
        name.orEmpty().replace('/', '-').trim().trimStart('.').ifEmpty { "file" }

    /** [name], or the first one like it that is free. */
    private fun free(folder: File, name: String): File {
        val stem = name.substringBeforeLast('.')
        val extension = name.substringAfterLast('.', "").let { if (it.isEmpty()) "" else ".$it" }
        return generateSequence(1) { it + 1 }
            .map { n -> File(folder, if (n == 1) name else "$stem ($n)$extension") }
            .first { !it.exists() }
    }

    private fun entries(uri: Uri): List<Entry> {
        val columns = arrayOf(
            Document.COLUMN_DOCUMENT_ID,
            Document.COLUMN_DISPLAY_NAME,
            Document.COLUMN_MIME_TYPE,
        )
        val found = mutableListOf<Entry>()
        resolver.query(uri, columns, null, null, null)?.use { cursor ->
            while (cursor.moveToNext()) {
                val isFolder = cursor.getString(2) == Document.MIME_TYPE_DIR
                found.add(Entry(cursor.getString(0), plain(cursor.getString(1)), isFolder))
            }
        }
        return found
    }

    private fun copyIn(uri: Uri, to: File) {
        val input = resolver.openInputStream(uri) ?: throw IOException("it cannot be read: $uri")
        input.use { from -> to.outputStream().use { from.copyTo(it, BUFFER) } }
    }

    fun fileInto(uri: Uri, folder: File): File {
        val name = entries(uri).firstOrNull()?.name ?: plain(uri.lastPathSegment)
        return free(folder, name).also { copyIn(uri, it) }
    }

    /** Everything in the chosen folder, inside a new one of [folder]. */
    fun treeInto(tree: Uri, folder: File): File {
        val place = File(folder, "show")
        fun copy(id: String, to: File, depth: Int) {
            if (!to.mkdirs()) throw IOException("no folder: $to")
            for (entry in entries(DocumentsContract.buildChildDocumentsUriUsingTree(tree, id))) {
                if (!entry.isFolder) {
                    val uri = DocumentsContract.buildDocumentUriUsingTree(tree, entry.id)
                    copyIn(uri, File(to, entry.name))
                } else if (depth < DEEPEST) {
                    copy(entry.id, File(to, entry.name), depth + 1)
                }
            }
        }
        val root = DocumentsContract.getTreeDocumentId(tree)
        // Before anything is copied: it may be a folder with all the music.
        val inside = entries(DocumentsContract.buildChildDocumentsUriUsingTree(tree, root))
        val isShow = { name: String -> SHOWS.any(name::endsWith) }
        if (inside.none { !it.isFolder && isShow(it.name) }) {
            throw IOException("the folder has no show")
        }
        copy(root, place, 0)
        return place
    }

    /** Copies what [folder] has inside, a folder each, to the chosen place. */
    fun folderTo(folder: File, tree: Uri): String {
        val root = DocumentsContract.buildDocumentUriUsingTree(
            tree, DocumentsContract.getTreeDocumentId(tree)
        )
        fun create(parent: Uri, type: String, name: String) =
            DocumentsContract.createDocument(resolver, parent, type, name)
                ?: throw IOException("it cannot be written: $name")

        fun copy(file: File, parent: Uri): Uri {
            if (file.isDirectory) {
                val made = create(parent, Document.MIME_TYPE_DIR, file.name)
                file.listFiles().orEmpty().forEach { copy(it, made) }
                return made
            }
            // With any other type the system may change the extension.
            val made = create(parent, "application/octet-stream", file.name)
            val output = resolver.openOutputStream(made) ?: throw IOException("no output: $made")
            output.use { to -> file.inputStream().use { it.copyTo(to, BUFFER) } }
            return made
        }
        copy(folder, root)
        return folder.name
    }

    private companion object {
        const val BUFFER = 256 * 1024

        /** The names of a show: the one of today, and that of the first versions. */
        val SHOWS = listOf(".fshow", ".fauste-live")

        /** Deeper than any show that this application makes. */
        const val DEEPEST = 8
    }
}
