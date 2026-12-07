package namsancad.suseona.com;

import android.content.ContentProvider;
import android.content.ContentValues;
import android.database.Cursor;
import android.database.MatrixCursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.OpenableColumns;

import java.io.File;
import java.io.FileNotFoundException;
import java.io.IOException;

/**
 * Serves the files the app shares (PNG and PDF exports) from {@code filesDir/share} to the app
 * the user picks in the share sheet. Not exported: the system grants the receiver read access to
 * the one URI per share through FLAG_GRANT_READ_URI_PERMISSION. Read-only, flat folder, no
 * path tricks (the canonical path must stay inside the folder). Used instead of androidx
 * FileProvider so the app needs no AndroidX dependency.
 */
public class ShareProvider extends ContentProvider {
    public static final String AUTHORITY = "namsancad.suseona.com.share";

    @Override
    public boolean onCreate() {
        return true;
    }

    /** The shared file a URI of the form content://AUTHORITY/name names, or null. */
    private File fileFor(Uri uri) {
        if (getContext() == null || uri.getPathSegments().size() != 1) {
            return null;
        }
        File dir = new File(getContext().getFilesDir(), "share");
        File f = new File(dir, uri.getLastPathSegment());
        try {
            String dirPath = dir.getCanonicalPath() + File.separator;
            return f.getCanonicalPath().startsWith(dirPath) && f.isFile() ? f : null;
        } catch (IOException e) {
            return null;
        }
    }

    @Override
    public ParcelFileDescriptor openFile(Uri uri, String mode) throws FileNotFoundException {
        File f = fileFor(uri);
        if (f == null || !"r".equals(mode)) {
            throw new FileNotFoundException(uri.toString());
        }
        return ParcelFileDescriptor.open(f, ParcelFileDescriptor.MODE_READ_ONLY);
    }

    @Override
    public Cursor query(Uri uri, String[] projection, String selection, String[] selectionArgs, String sortOrder) {
        File f = fileFor(uri);
        if (f == null) {
            return null;
        }
        String[] cols = projection != null ? projection : new String[] {OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE};
        MatrixCursor c = new MatrixCursor(cols, 1);
        Object[] row = new Object[cols.length];
        for (int i = 0; i < cols.length; i++) {
            if (OpenableColumns.DISPLAY_NAME.equals(cols[i])) {
                row[i] = f.getName();
            } else if (OpenableColumns.SIZE.equals(cols[i])) {
                row[i] = f.length();
            }
        }
        c.addRow(row);
        return c;
    }

    @Override
    public String getType(Uri uri) {
        String name = uri.getLastPathSegment() == null ? "" : uri.getLastPathSegment().toLowerCase();
        if (name.endsWith(".png")) {
            return "image/png";
        }
        return name.endsWith(".pdf") ? "application/pdf" : "application/octet-stream";
    }

    @Override
    public Uri insert(Uri uri, ContentValues values) {
        throw new UnsupportedOperationException("read-only");
    }

    @Override
    public int delete(Uri uri, String selection, String[] selectionArgs) {
        throw new UnsupportedOperationException("read-only");
    }

    @Override
    public int update(Uri uri, ContentValues values, String selection, String[] selectionArgs) {
        throw new UnsupportedOperationException("read-only");
    }
}
