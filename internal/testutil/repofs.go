package testutil

import (
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"testing"
	"testing/fstest"
)

const profileSchemas = `from __future__ import annotations

from datetime import date, datetime, time
from decimal import Decimal
from typing import Annotated, Any, Dict, List, Literal, Optional
from uuid import UUID

from pydantic import BaseModel, Field


# [agree:profile:source]
class ProfileSource(BaseModel):
    user_id: int
    username: str
    email: Optional[str]
    tags: list[str]
    preferences: dict[str, Any]
    aliases: List[str]
    metadata: Dict[str, list[int | None]]
    scores: tuple[int, float]
    permissions: set[str]
    audit: Annotated[dict[str, str], Field(default_factory=dict)]
    contact_id: UUID | None
    created_at: datetime
    birthday: date | None
    wake_time: time
    credit: Decimal
    status: Literal["active", "inactive"]
    anything: Any


# [agree:profile:some]
class ProfilePatch(BaseModel):
    email: str | None
    tags: list[str]
    metadata: dict[str, list[Optional[int]]]
    contact_id: Optional[UUID]
    status: Literal["active", "inactive"]
`

const profileSchemasWithMismatch = `from __future__ import annotations

from datetime import date, datetime, time
from decimal import Decimal
from typing import Annotated, Any, Dict, List, Literal, Optional
from uuid import UUID

from pydantic import BaseModel, Field


# [agree:profile:source]
class ProfileSource(BaseModel):
    user_id: int
    username: str
    email: Optional[str]
    tags: list[str]
    preferences: dict[str, Any]
    aliases: List[str]
    metadata: Dict[str, list[int | None]]
    scores: tuple[int, float]
    permissions: set[str]
    audit: Annotated[dict[str, str], Field(default_factory=dict)]
    contact_id: UUID | None
    created_at: datetime
    birthday: date | None
    wake_time: time
    credit: Decimal
    status: Literal["active", "inactive"]
    anything: Any


# [agree:profile:some]
class ProfilePatch(BaseModel):
    email: int | None
    tags: list[str]
    metadata: dict[str, list[Optional[int]]]
    contact_id: Optional[UUID]
    status: Literal["active", "inactive"]
`

const payloadSchemas = `from __future__ import annotations

from typing import Dict, List, Optional, Union

from pydantic import BaseModel


# [agree:payload:source]
class PayloadSource(BaseModel):
    payload: dict[str, list[dict[str, int | str | None]]]
    attributes: list[dict[str, str | int]]
    config: dict[str, dict[str, list[float]]]
    matrix: list[list[int]]
    fallback_ids: Union[list[int], None]
    tuple_data: tuple[dict[str, str], int, Optional[float]]
    indexed: Dict[str, List[Optional[int]]]


# [agree:payload:all]
class PayloadReplica(BaseModel):
    payload: Dict[str, List[Dict[str, Optional[Union[int, str]]]]]
    attributes: list[dict[str, int | str]]
    config: Dict[str, Dict[str, List[float]]]
    matrix: List[List[int]]
    fallback_ids: Optional[List[int]]
    tuple_data: tuple[Dict[str, str], int, float | None]
    indexed: dict[str, list[int | None]]
`

const profileSchemasTS = `// [agree:profile:source]
export interface ProfileSource {
  userId: number;
  username: string;
  email: string | null;
  tags: string[];
  preferences: { theme: string; retries: number };
  createdAt: Date;
  status: "active" | "inactive";
  anything: unknown;
}

/* [agree:profile:some] */
export type ProfilePatch = {
  email?: string | null;
  tags?: string[];
  status?: "active" | "inactive";
};
`

const profileSchemasTSWithMismatch = `// [agree:profile:source]
export interface ProfileSource {
  userId: number;
  username: string;
  email: string | null;
  tags: string[];
  preferences: { theme: string; retries: number };
  createdAt: Date;
  status: "active" | "inactive";
  anything: unknown;
}

/* [agree:profile:some] */
export type ProfilePatch = {
  email?: number | null;
  tags?: string[];
  status?: "active" | "inactive";
};
`

const payloadSchemasTS = `import { z } from "zod";

// [agree:payload:source]
export const PayloadSource = z.object({
  payload: z.object({
    id: z.number(),
    tags: z.array(z.string()),
  }),
  note: z.string().nullable(),
  aliases: z.string().array().nullish(),
  enabled: z.boolean().optional(),
});

/* [agree:payload:all] */
export const PayloadReplica = z.object({
  payload: z.object({
    id: z.number(),
    tags: z.array(z.string()),
  }),
  note: z.string().nullable(),
  aliases: z.string().array().nullish(),
  enabled: z.boolean().optional(),
});
`

const mixedSourcePy = `from pydantic import BaseModel

# [agree:event:source]
class EventSource(BaseModel):
    id: str
    name: str
    tags: list[str]
`

const mixedReplicaTS = `// [agree:event:all]
export interface EventReplica {
  id: string;
  name: string;
  tags: string[];
}
`

func PydanticRepoFS() fs.FS {
	return fstest.MapFS{
		"test_repo/profile_schemas.py": &fstest.MapFile{
			Data: []byte(profileSchemas),
		},
		"test_repo/payload_schemas.py": &fstest.MapFile{
			Data: []byte(payloadSchemas),
		},
	}
}

func MaterializePydanticRepo(t testing.TB) string {
	t.Helper()

	root := t.TempDir()
	WriteFSToDir(t, PydanticRepoFS(), root)

	return filepath.Join(root, "test_repo")
}

func PydanticRepoWithMismatchFS() fs.FS {
	return fstest.MapFS{
		"test_repo/profile_schemas.py": &fstest.MapFile{
			Data: []byte(profileSchemasWithMismatch),
		},
		"test_repo/payload_schemas.py": &fstest.MapFile{
			Data: []byte(payloadSchemas),
		},
	}
}

func MaterializePydanticRepoWithMismatch(t testing.TB) string {
	t.Helper()

	root := t.TempDir()
	WriteFSToDir(t, PydanticRepoWithMismatchFS(), root)

	return filepath.Join(root, "test_repo")
}

func TypeScriptRepoFS() fs.FS {
	return fstest.MapFS{
		"test_repo/profile_schemas.ts": &fstest.MapFile{
			Data: []byte(profileSchemasTS),
		},
		"test_repo/payload_schemas.ts": &fstest.MapFile{
			Data: []byte(payloadSchemasTS),
		},
	}
}

func MaterializeTypeScriptRepo(t testing.TB) string {
	t.Helper()

	root := t.TempDir()
	WriteFSToDir(t, TypeScriptRepoFS(), root)

	return filepath.Join(root, "test_repo")
}

func TypeScriptRepoWithMismatchFS() fs.FS {
	return fstest.MapFS{
		"test_repo/profile_schemas.ts": &fstest.MapFile{
			Data: []byte(profileSchemasTSWithMismatch),
		},
		"test_repo/payload_schemas.ts": &fstest.MapFile{
			Data: []byte(payloadSchemasTS),
		},
	}
}

func MaterializeTypeScriptRepoWithMismatch(t testing.TB) string {
	t.Helper()

	root := t.TempDir()
	WriteFSToDir(t, TypeScriptRepoWithMismatchFS(), root)

	return filepath.Join(root, "test_repo")
}

func MixedLanguageRepoFS() fs.FS {
	return fstest.MapFS{
		"test_repo/event_source.py": &fstest.MapFile{
			Data: []byte(mixedSourcePy),
		},
		"test_repo/event_replica.ts": &fstest.MapFile{
			Data: []byte(mixedReplicaTS),
		},
	}
}

func MaterializeMixedLanguageRepo(t testing.TB) string {
	t.Helper()

	root := t.TempDir()
	WriteFSToDir(t, MixedLanguageRepoFS(), root)

	return filepath.Join(root, "test_repo")
}

func WriteFSToDir(t testing.TB, source fs.FS, dstRoot string) {
	t.Helper()

	err := fs.WalkDir(source, ".", func(path string, entry fs.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}
		if path == "." || entry.IsDir() {
			return nil
		}

		data, err := fs.ReadFile(source, path)
		if err != nil {
			return fmt.Errorf("read %s: %w", path, err)
		}

		targetPath := filepath.Join(dstRoot, filepath.FromSlash(path))
		if err := os.MkdirAll(filepath.Dir(targetPath), 0o755); err != nil {
			return fmt.Errorf("mkdir %s: %w", filepath.Dir(targetPath), err)
		}
		if err := os.WriteFile(targetPath, data, 0o644); err != nil {
			return fmt.Errorf("write %s: %w", targetPath, err)
		}
		return nil
	})
	if err != nil {
		t.Fatalf("materialize fs: %v", err)
	}
}

func RequireDocker(t testing.TB) {
	t.Helper()

	cmd := exec.Command("docker", "info")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Skipf("docker not available for integration test: %v (%s)", err, string(out))
	}
}
