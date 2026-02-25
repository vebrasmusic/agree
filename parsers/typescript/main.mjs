import fs from "node:fs";
import path from "node:path";
import fg from "fast-glob";
import { Node, Project, SyntaxKind } from "ts-morph";

const AGREE_TAG_PATTERN = /\[agree:([a-zA-Z0-9_-]+):(source|some|all|strict)\]/i;
const WRAPPER_NAMES = new Set(["optional", "nullable", "nullish", "array"]);

function main() {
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

  const multiMaps = [];

  for (const filePath of files) {
    const sourceText = fs.readFileSync(filePath, "utf8");
    const sourceFile = project.createSourceFile(filePath, sourceText, { overwrite: true });

    const relPath = toPosix(path.relative(root, filePath));
    const entities = extractEntitiesFromSourceFile(sourceFile, sourceText, relPath);
    if (Object.keys(entities).length > 0) {
      multiMaps.push(entities);
    }
  }

  process.stdout.write(JSON.stringify({ multi_maps: multiMaps }));
}

function parseArgs(argv) {
  if (argv.length === 0) {
    throw new Error("missing path argument");
  }

  const out = {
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

function normalizeExclude(entry) {
  return entry.trim().replace(/^[/\\]+|[/\\]+$/g, "").replace(/\\/g, "/");
}

function buildIgnorePatterns(excludeDirs) {
  const patterns = [];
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

function extractEntitiesFromSourceFile(sourceFile, sourceText, relPath) {
  const entities = {};

  for (const iface of sourceFile.getInterfaces()) {
    const tag = parseAgreeTag(iface, sourceText);
    if (!tag) {
      continue;
    }

    const attrs = [];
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

    const attrs = [];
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

function parseAgreeTag(node, sourceText) {
  const ranges = node.getLeadingCommentRanges();
  if (!ranges || ranges.length === 0) {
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
    const agreeTypeMap = {
      source: 0,
      some: 1,
      all: 2,
    };

    return {
      entity: match[1],
      agreeType: agreeTypeMap[kind],
    };
  }

  return null;
}

function buildPropertyAttribute(member, sourceFile) {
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

function parseTypeNode(node) {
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
      const element = node.getElementTypeNode();
      return dedupe(["array", ...parseTypeNode(element)]);
    }
    case SyntaxKind.TupleType: {
      const out = ["tuple"];
      for (const el of node.getElements()) {
        out.push(...parseTypeNode(el));
      }
      return dedupe(out);
    }
    case SyntaxKind.ParenthesizedType:
      return parseTypeNode(node.getTypeNode());
    case SyntaxKind.UnionType: {
      const unionTypes = node.getTypeNodes();
      const out = [];
      for (const item of unionTypes) {
        out.push(...parseTypeNode(item));
      }
      return dedupe(out);
    }
    case SyntaxKind.IntersectionType: {
      const out = [];
      for (const item of node.getTypeNodes()) {
        out.push(...parseTypeNode(item));
      }
      return dedupe(out);
    }
    case SyntaxKind.LiteralType: {
      const literal = node.getLiteral();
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
      const out = ["object"];
      for (const member of node.getMembers()) {
        if (!Node.isPropertySignature(member)) {
          continue;
        }
        out.push(...parseTypeNode(member.getTypeNode()));
      }
      return dedupe(out);
    }
    case SyntaxKind.TypeReference:
      return parseTypeReference(node);
    default:
      return ["unknown"];
  }
}

function parseTypeReference(node) {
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
    const out = ["object"];
    for (const arg of args) {
      out.push(...parseTypeNode(arg));
    }
    return dedupe(out);
  }

  if (lower === "date") {
    return ["date"];
  }

  const primitiveAliases = {
    string: ["string"],
    number: ["number"],
    boolean: ["boolean"],
    unknown: ["unknown"],
    any: ["any"],
  };

  return primitiveAliases[lower] ?? ["unknown"];
}

function findRootZodObjectLiteral(expr) {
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

function parseZodObjectAttributes(objectLiteral, sourceFile) {
  const attrs = [];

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

function parseZodExpression(expr) {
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
    const out = ["tuple"];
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
    const out = ["enum"];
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

function parseZodObjectType(arg) {
  if (!arg || !Node.isObjectLiteralExpression(arg)) {
    return ["object"];
  }

  const out = ["object"];
  for (const prop of arg.getProperties()) {
    if (!Node.isPropertyAssignment(prop)) {
      continue;
    }
    out.push(...parseZodExpression(prop.getInitializer()));
  }
  return dedupe(out);
}

function isZIdentifier(node) {
  return Node.isIdentifier(node) && node.getText() === "z";
}

function sanitizePropertyName(raw) {
  return raw.replace(/^['"`]|['"`]$/g, "");
}

function appendType(types, type) {
  return dedupe([...types, type]);
}

function dedupe(values) {
  const seen = new Set();
  const out = [];
  for (const value of values) {
    if (!value || seen.has(value)) {
      continue;
    }
    seen.add(value);
    out.push(value);
  }
  return out;
}

function pushSchema(entities, entity, schema) {
  if (!entities[entity]) {
    entities[entity] = [];
  }
  entities[entity].push(schema);
}

function toPosix(filePath) {
  return filePath.split(path.sep).join("/");
}

main();
