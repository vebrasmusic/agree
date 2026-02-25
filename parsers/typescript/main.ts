import fs from "node:fs";
import path from "node:path";
import fg from "fast-glob";
import {
  Node,
  Project,
  SyntaxKind,
  type CommentRange,
  type Expression,
  type ObjectLiteralExpression,
  type PropertySignature,
  type SourceFile,
  type TypeNode,
  type TypeReferenceNode,
} from "ts-morph";

type AgreeType = 0 | 1 | 2;
type TypeToken = string;
type AgreeTagKind = "source" | "some" | "all";

interface ParsedArgs {
  path: string;
  glob: string;
  excludeDirs: string[];
}

interface Attribute {
  name: string;
  starting_line_number: number;
  types: TypeToken[];
  raw_text: string;
}

interface Schema {
  name: string;
  starting_line_number: number;
  agree_type: AgreeType;
  attributes: Attribute[];
  file_path: string;
}

type EntitySchemas = Record<string, Schema[]>;

interface ParserOutput {
  multi_maps: EntitySchemas[];
}

interface AgreeTag {
  entity: string;
  agreeType: AgreeType;
}

interface AgreeTagTarget {
  getLeadingCommentRanges(): CommentRange[];
  getStart(): number;
}

const AGREE_TAG_PATTERN = /\[agree:([a-zA-Z0-9_-]+):(source|some|all|strict)\]/i;
const WRAPPER_NAMES = new Set<string>(["optional", "nullable", "nullish", "array"]);
const AGREE_TYPE_MAP: Record<AgreeTagKind, AgreeType> = {
  source: 0,
  some: 1,
  all: 2,
};

function main(): void {
  const args = parseArgs(process.argv.slice(2));
  const root = path.resolve(args.path);

  const ignore = buildIgnorePatterns(args.excludeDirs);
  const files = fg.sync(args.glob, {
    cwd: root,
    absolute: true,
    onlyFiles: true,
    ignore,
    braceExpansion: true,
  });

  const project = new Project({
    skipAddingFilesFromTsConfig: true,
  });

  const multiMaps: EntitySchemas[] = [];

  for (const filePath of files) {
    const sourceText = fs.readFileSync(filePath, "utf8");
    const sourceFile = project.createSourceFile(filePath, sourceText, { overwrite: true });

    const relPath = toPosix(path.relative(root, filePath));
    const entities = extractEntitiesFromSourceFile(sourceFile, sourceText, relPath);
    if (Object.keys(entities).length > 0) {
      multiMaps.push(entities);
    }
  }

  const output: ParserOutput = { multi_maps: multiMaps };
  process.stdout.write(JSON.stringify(output));
}

function parseArgs(argv: string[]): ParsedArgs {
  if (argv.length === 0) {
    throw new Error("missing path argument");
  }

  const out: ParsedArgs = {
    path: argv[0],
    glob: "**/*.{ts,tsx}",
    excludeDirs: [],
  };

  for (let i = 1; i < argv.length; i += 1) {
    const arg = argv[i];
    if (arg === "--glob") {
      out.glob = argv[i + 1] ?? out.glob;
      i += 1;
      continue;
    }
    if (arg === "--exclude-dir") {
      const raw = argv[i + 1] ?? "";
      const cleaned = normalizeExclude(raw);
      if (cleaned) {
        out.excludeDirs.push(cleaned);
      }
      i += 1;
    }
  }

  return out;
}

function normalizeExclude(entry: string): string {
  return entry.trim().replace(/^[/\\]+|[/\\]+$/g, "").replace(/\\/g, "/");
}

function buildIgnorePatterns(excludeDirs: string[]): string[] {
  const patterns: string[] = [];
  for (const raw of excludeDirs) {
    const dir = normalizeExclude(raw);
    if (!dir) {
      continue;
    }
    patterns.push(`**/${dir}`);
    patterns.push(`**/${dir}/**`);
  }
  return patterns;
}

function extractEntitiesFromSourceFile(sourceFile: SourceFile, sourceText: string, relPath: string): EntitySchemas {
  const entities: EntitySchemas = {};

  for (const iface of sourceFile.getInterfaces()) {
    const tag = parseAgreeTag(iface, sourceText);
    if (!tag) {
      continue;
    }

    const attrs: Attribute[] = [];
    for (const member of iface.getMembers()) {
      if (!Node.isPropertySignature(member)) {
        continue;
      }
      const attr = buildPropertyAttribute(member, sourceFile);
      if (attr) {
        attrs.push(attr);
      }
    }

    pushSchema(entities, tag.entity, {
      name: iface.getName(),
      starting_line_number: sourceFile.getLineAndColumnAtPos(iface.getStart()).line,
      agree_type: tag.agreeType,
      attributes: attrs,
      file_path: relPath,
    });
  }

  for (const alias of sourceFile.getTypeAliases()) {
    const tag = parseAgreeTag(alias, sourceText);
    if (!tag) {
      continue;
    }

    const typeNode = alias.getTypeNode();
    if (!typeNode || !Node.isTypeLiteral(typeNode)) {
      continue;
    }

    const attrs: Attribute[] = [];
    for (const member of typeNode.getMembers()) {
      if (!Node.isPropertySignature(member)) {
        continue;
      }
      const attr = buildPropertyAttribute(member, sourceFile);
      if (attr) {
        attrs.push(attr);
      }
    }

    pushSchema(entities, tag.entity, {
      name: alias.getName(),
      starting_line_number: sourceFile.getLineAndColumnAtPos(alias.getStart()).line,
      agree_type: tag.agreeType,
      attributes: attrs,
      file_path: relPath,
    });
  }

  for (const stmt of sourceFile.getVariableStatements()) {
    const tag = parseAgreeTag(stmt, sourceText);
    if (!tag) {
      continue;
    }

    for (const decl of stmt.getDeclarations()) {
      if (!Node.isIdentifier(decl.getNameNode())) {
        continue;
      }

      const initializer = decl.getInitializer();
      const objectLiteral = findRootZodObjectLiteral(initializer);
      if (!objectLiteral) {
        continue;
      }

      const attrs = parseZodObjectAttributes(objectLiteral, sourceFile);
      pushSchema(entities, tag.entity, {
        name: decl.getNameNode().getText(),
        starting_line_number: sourceFile.getLineAndColumnAtPos(decl.getStart()).line,
        agree_type: tag.agreeType,
        attributes: attrs,
        file_path: relPath,
      });
    }
  }

  return entities;
}

function parseAgreeTag(node: AgreeTagTarget, sourceText: string): AgreeTag | null {
  const ranges = node.getLeadingCommentRanges();
  if (ranges.length === 0) {
    return null;
  }

  for (let i = ranges.length - 1; i >= 0; i -= 1) {
    const range = ranges[i];
    const match = range.getText().match(AGREE_TAG_PATTERN);
    if (!match) {
      continue;
    }

    const between = sourceText.slice(range.getEnd(), node.getStart());
    if (/[^\s]/.test(between)) {
      continue;
    }
    if (/\n\s*\n/.test(between)) {
      continue;
    }

    const kindRaw = match[2].toLowerCase();
    const kind = kindRaw === "strict" ? "all" : kindRaw;
    if (kind !== "source" && kind !== "some" && kind !== "all") {
      continue;
    }

    return {
      entity: match[1],
      agreeType: AGREE_TYPE_MAP[kind],
    };
  }

  return null;
}

function buildPropertyAttribute(member: PropertySignature, sourceFile: SourceFile): Attribute | null {
  const nameNode = member.getNameNode();
  if (!nameNode) {
    return null;
  }

  const typeNode = member.getTypeNode();
  const types = parseTypeNode(typeNode);

  return {
    name: sanitizePropertyName(nameNode.getText()),
    starting_line_number: sourceFile.getLineAndColumnAtPos(member.getStart()).line,
    types,
    raw_text: member.getText().trim(),
  };
}

function parseTypeNode(node: TypeNode | undefined): TypeToken[] {
  if (!node) {
    return ["unknown"];
  }

  switch (node.getKind()) {
    case SyntaxKind.StringKeyword:
      return ["string"];
    case SyntaxKind.NumberKeyword:
      return ["number"];
    case SyntaxKind.BooleanKeyword:
      return ["boolean"];
    case SyntaxKind.AnyKeyword:
      return ["any"];
    case SyntaxKind.UnknownKeyword:
      return ["unknown"];
    case SyntaxKind.NullKeyword:
      return ["null"];
    case SyntaxKind.ArrayType: {
      const element = (node as TypeNode & { getElementTypeNode(): TypeNode }).getElementTypeNode();
      return dedupe(["array", ...parseTypeNode(element)]);
    }
    case SyntaxKind.TupleType: {
      const out: TypeToken[] = ["tuple"];
      const elements = (node as TypeNode & { getElements(): TypeNode[] }).getElements();
      for (const el of elements) {
        out.push(...parseTypeNode(el));
      }
      return dedupe(out);
    }
    case SyntaxKind.ParenthesizedType:
      return parseTypeNode((node as TypeNode & { getTypeNode(): TypeNode }).getTypeNode());
    case SyntaxKind.UnionType: {
      const unionTypes = (node as TypeNode & { getTypeNodes(): TypeNode[] }).getTypeNodes();
      const out: TypeToken[] = [];
      for (const item of unionTypes) {
        out.push(...parseTypeNode(item));
      }
      return dedupe(out);
    }
    case SyntaxKind.IntersectionType: {
      const out: TypeToken[] = [];
      const typeNodes = (node as TypeNode & { getTypeNodes(): TypeNode[] }).getTypeNodes();
      for (const item of typeNodes) {
        out.push(...parseTypeNode(item));
      }
      return dedupe(out);
    }
    case SyntaxKind.LiteralType: {
      const literal = (node as TypeNode & { getLiteral(): Expression }).getLiteral();
      if (literal.getKind() === SyntaxKind.NullKeyword || literal.getKind() === SyntaxKind.UndefinedKeyword) {
        return ["null"];
      }
      if (Node.isStringLiteral(literal) || Node.isNoSubstitutionTemplateLiteral(literal)) {
        return ["enum", "string"];
      }
      if (Node.isNumericLiteral(literal)) {
        return ["enum", "number"];
      }
      if (literal.getKind() === SyntaxKind.TrueKeyword || literal.getKind() === SyntaxKind.FalseKeyword) {
        return ["enum", "boolean"];
      }
      return ["enum"];
    }
    case SyntaxKind.TypeLiteral: {
      if (!Node.isTypeLiteral(node)) {
        return ["unknown"];
      }
      const out: TypeToken[] = ["object"];
      for (const member of node.getMembers()) {
        if (!Node.isPropertySignature(member)) {
          continue;
        }
        out.push(...parseTypeNode(member.getTypeNode()));
      }
      return dedupe(out);
    }
    case SyntaxKind.TypeReference:
      return parseTypeReference(node as TypeReferenceNode);
    default:
      return ["unknown"];
  }
}

function parseTypeReference(node: TypeReferenceNode): TypeToken[] {
  const name = node.getTypeName().getText();
  const lower = name.toLowerCase();
  const args = node.getTypeArguments();

  if (lower === "array" || lower === "readonlyarray") {
    if (args.length === 0) {
      return ["array"];
    }
    return dedupe(["array", ...parseTypeNode(args[0])]);
  }
  if (lower === "set") {
    if (args.length === 0) {
      return ["set"];
    }
    return dedupe(["set", ...parseTypeNode(args[0])]);
  }
  if (lower === "record") {
    const out: TypeToken[] = ["object"];
    for (const arg of args) {
      out.push(...parseTypeNode(arg));
    }
    return dedupe(out);
  }

  if (lower === "date") {
    return ["date"];
  }

  const primitiveAliases: Record<string, TypeToken[]> = {
    string: ["string"],
    number: ["number"],
    boolean: ["boolean"],
    unknown: ["unknown"],
    any: ["any"],
  };

  return primitiveAliases[lower] ?? ["unknown"];
}

function findRootZodObjectLiteral(expr: Expression | undefined): ObjectLiteralExpression | null {
  if (!expr) {
    return null;
  }

  if (Node.isParenthesizedExpression(expr)) {
    return findRootZodObjectLiteral(expr.getExpression());
  }

  if (!Node.isCallExpression(expr)) {
    return null;
  }

  const callee = expr.getExpression();
  if (!Node.isPropertyAccessExpression(callee)) {
    return null;
  }

  const method = callee.getName();
  const baseExpr = callee.getExpression();

  if (method === "object" && isZIdentifier(baseExpr)) {
    const [arg] = expr.getArguments();
    if (arg && Node.isObjectLiteralExpression(arg)) {
      return arg;
    }
    return null;
  }

  if (WRAPPER_NAMES.has(method)) {
    return findRootZodObjectLiteral(baseExpr);
  }

  return null;
}

function parseZodObjectAttributes(objectLiteral: ObjectLiteralExpression, sourceFile: SourceFile): Attribute[] {
  const attrs: Attribute[] = [];

  for (const prop of objectLiteral.getProperties()) {
    if (!Node.isPropertyAssignment(prop)) {
      continue;
    }

    const nameNode = prop.getNameNode();
    const initializer = prop.getInitializer();
    attrs.push({
      name: sanitizePropertyName(nameNode.getText()),
      starting_line_number: sourceFile.getLineAndColumnAtPos(prop.getStart()).line,
      types: parseZodExpression(initializer),
      raw_text: prop.getText().trim(),
    });
  }

  return attrs;
}

function parseZodExpression(expr: Expression | undefined): TypeToken[] {
  if (!expr) {
    return ["unknown"];
  }

  if (Node.isParenthesizedExpression(expr)) {
    return parseZodExpression(expr.getExpression());
  }

  if (!Node.isCallExpression(expr)) {
    return ["unknown"];
  }

  const callee = expr.getExpression();
  if (!Node.isPropertyAccessExpression(callee)) {
    return ["unknown"];
  }

  const method = callee.getName();
  const baseExpr = callee.getExpression();
  const args = expr.getArguments();

  if (method === "object" && isZIdentifier(baseExpr)) {
    const [arg] = args;
    return parseZodObjectType(arg);
  }

  if (method === "array") {
    if (isZIdentifier(baseExpr)) {
      if (args.length === 0) {
        return ["array"];
      }
      return dedupe(["array", ...parseZodExpression(args[0])]);
    }
    return dedupe(["array", ...parseZodExpression(baseExpr)]);
  }

  if (method === "tuple" && isZIdentifier(baseExpr)) {
    const [arg] = args;
    const out: TypeToken[] = ["tuple"];
    if (arg && Node.isArrayLiteralExpression(arg)) {
      for (const el of arg.getElements()) {
        out.push(...parseZodExpression(el));
      }
    }
    return dedupe(out);
  }

  if (method === "set" && isZIdentifier(baseExpr)) {
    if (args.length === 0) {
      return ["set"];
    }
    return dedupe(["set", ...parseZodExpression(args[0])]);
  }

  if (method === "enum" && isZIdentifier(baseExpr)) {
    return ["enum", "string"];
  }

  if (method === "literal" && isZIdentifier(baseExpr)) {
    const [arg] = args;
    const out: TypeToken[] = ["enum"];
    if (arg) {
      if (Node.isStringLiteral(arg) || Node.isNoSubstitutionTemplateLiteral(arg)) {
        out.push("string");
      } else if (Node.isNumericLiteral(arg)) {
        out.push("number");
      } else if (arg.getKind() === SyntaxKind.TrueKeyword || arg.getKind() === SyntaxKind.FalseKeyword) {
        out.push("boolean");
      }
    }
    return dedupe(out);
  }

  if (method === "nullable" || method === "nullish" || method === "optional") {
    if (isZIdentifier(baseExpr)) {
      if (args.length === 0) {
        return method === "optional" ? ["unknown"] : ["null"];
      }
      if (method === "optional") {
        return parseZodExpression(args[0]);
      }
      return appendType(parseZodExpression(args[0]), "null");
    }
    if (method === "optional") {
      return parseZodExpression(baseExpr);
    }
    return appendType(parseZodExpression(baseExpr), "null");
  }

  if (isZIdentifier(baseExpr)) {
    switch (method) {
      case "string":
        return ["string"];
      case "number":
        return ["number"];
      case "boolean":
        return ["boolean"];
      case "any":
        return ["any"];
      case "unknown":
        return ["unknown"];
      case "null":
        return ["null"];
      case "date":
        return ["date"];
      default:
        return ["unknown"];
    }
  }

  return ["unknown"];
}

function parseZodObjectType(arg: Expression | undefined): TypeToken[] {
  if (!arg || !Node.isObjectLiteralExpression(arg)) {
    return ["object"];
  }

  const out: TypeToken[] = ["object"];
  for (const prop of arg.getProperties()) {
    if (!Node.isPropertyAssignment(prop)) {
      continue;
    }
    out.push(...parseZodExpression(prop.getInitializer()));
  }
  return dedupe(out);
}

function isZIdentifier(node: Expression): boolean {
  return Node.isIdentifier(node) && node.getText() === "z";
}

function sanitizePropertyName(raw: string): string {
  return raw.replace(/^['"`]|['"`]$/g, "");
}

function appendType(types: TypeToken[], type: TypeToken): TypeToken[] {
  return dedupe([...types, type]);
}

function dedupe(values: TypeToken[]): TypeToken[] {
  const seen = new Set<TypeToken>();
  const out: TypeToken[] = [];
  for (const value of values) {
    if (!value || seen.has(value)) {
      continue;
    }
    seen.add(value);
    out.push(value);
  }
  return out;
}

function pushSchema(entities: EntitySchemas, entity: string, schema: Schema): void {
  if (!entities[entity]) {
    entities[entity] = [];
  }
  entities[entity].push(schema);
}

function toPosix(filePath: string): string {
  return filePath.split(path.sep).join("/");
}

main();
