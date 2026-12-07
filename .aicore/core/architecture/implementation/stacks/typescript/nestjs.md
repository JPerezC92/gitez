# TypeScript — NestJS implementation guide

> **Status:** reference
> **Reviewed:** documentation only; implementation conformance not assessed

## Applicability and ownership

Applies to TypeScript/TSX backend application source using the NestJS reference architecture and import conventions for its tests (B1). Read the common contract and backend shape under `.aicore/core/architecture/README.md` → `## Purpose and selection`. NestJS, database, Zod, and JSend names are preserved reference mappings, not destination bindings; the JSend envelope shape is the published contract (`C14`), and the library that implements it stays a reference mapping. Other frameworks/languages require their own mapping. Documentation review is not code-conformance evidence.

## Structure and dependency mapping

Bind backend folders to `domain/`, `application/use-cases/`, and `infrastructure/` (B1). All NestJS code is infrastructure-owned (C1).

For B4, a compact aggregate maps to `domain/order/order.entity.ts`, `order.repository.ts` and `shipping-address.value-object.ts`. At a second entity module, place root and child modules in `domain/order/entities/`; at a second value module use `domain/order/value-objects/`. Other roles map likewise inside `order/`. The repository port remains aggregate-local even if a role folder separates it physically from its root. A root-only aggregate has no artificial child directories.

## Domain and ports

- Entities use aggregate-local C10 filenames, a private constructor, `private readonly` storage, getter method per field and static `create()`/`reconstitute()` factories (C2, C8, B1). A transition returns `Order | OrderClosedError`, constructing a same-identity replacement. Copy mutable inputs and protect nested objects/collections; expose immutable values or defensive copies, not writable aliases. TypeScript `readonly`/`ReadonlyArray` alone is not runtime protection. Root methods may construct children internally while enforcing child/cross-part invariants. No `@nestjs/`, `drizzle-orm`, or infrastructure imports.
- C8 value objects use framework-free value-equality classes. Events use immutable payload objects and a protected read-only pending collection on the returned aggregate. Reconstitution validates stored state without creation replay; corrupt-state exceptions retain C5 semantics. Plain interfaces/type aliases map intentional records/projections, not entity behavior.
- Repository interfaces use aggregate-local `order.repository.ts`; export `const X_REPOSITORY = Symbol('X_REPOSITORY')`. `findById(): Promise<Order | null>` maps C9 lookup. Query interfaces return domain `OrderSummary` projections; other ports use `clock.port.ts`-style names. No framework/storage imports (B1/C2/C9).
- Errors use business-owned `order-closed.error.ts`-style paths (B4, C10); extend `DomainError`, with `readonly code` from `ERROR_CODES.*`, not a raw string. Constructor calls `super(ERROR_MESSAGES[ERROR_CODES.*](id))`.
- Register codes in `shared/domain/errors/error-codes.ts`: SCREAMING_SNAKE_CASE, `_NOT_FOUND`, `_ALREADY_EXISTS`, or another suffix with HTTP mapping. Register messages as lambdas, not plain strings, in `shared/domain/errors/error.messages.ts` (C2).

## Application operations

For C3/C5/B2, at L3 (`C11`), use an undecorated TypeScript class, not a function/plain object: `<Verb><Object>UseCase` in `application/use-cases/<verb>-<object>.use-case.ts`, with public `execute(): Promise<Order | DomainError>` (or the operation's concrete result union). Constructor parameter types name repository/service interfaces. No `@Injectable()`, `@Controller()`, or other NestJS decorator. The empty lookup branch maps to `if (order === null) return new OrderNotFoundError(id)`; `NotFoundException` is excluded here and in repositories.

For C9, bind the transition result, narrow its error union, and explicitly save the replacement object. Transaction coordination uses an injected domain capability if needed; its infrastructure implementation supplies database transaction/session behavior. The application publication flow handles pending facts after successful persistence and names its reliability/failure strategy where required; no NestJS bus dependency is introduced into domain/application.

## Adapters and delivery

### Adapters and repositories

- `infrastructure/adapters/{entity}.adapter.ts`: `{Entity}Adapter` class, static `toDomain(record): EntityType`, only static methods. For entities this calls `reconstitute()`, not creation. DB types imported with `import type` from `@repo/database`. `order.row.ts`/`order.model.ts` remain infrastructure records; query adapters construct domain projections (C8–C10).
- `infrastructure/repositories/{entity}.repository.ts`: implements domain interface (`implements IXRepository`), no `@Injectable()`. Constructor receives `db: Database`, with no `@Inject` parameter decorator. Use adapter `toDomain()`, never inline entity construction; no business rules (C4/B3).

### Controllers

- `infrastructure/{module}.controller.ts`, never module root. Inject use cases directly; no service facade or facade `service.ts`.
- The controller is the Interface responsibility (`C12`): it parses the request, maps it in one step, delegates, and serializes the result. It injects use cases — never a repository, adapter or database handle — and imports no persistence implementation (`C13`), even though both sit under `infrastructure/`. Its technical imports (validation, serialization, framework metadata) are permitted; they are not edges into the architecture.
- Success wraps as `return { status: 'success' as const, data }`. For use cases returning `T | DomainError`, check `if (result instanceof DomainError) throw result` at this delivery boundary. The response carries the appropriate HTTP status, and `data` holds the endpoint's payload, which may be null.
- Success documentation uses `@ZodResponse({ status, description, type })`; errors use `@ApiResponse({ status: 4xx, type: JSendFailDto })`.
- Define JSend DTOs at file top: `class JSendXDto extends createZodDto(jsendSuccess(xSchema)) {}`. Serialization is controller-owned, not business-operation-owned (C5/C6/B3).
- The module registers a global exception filter that binds a thrown domain error to the `fail` shape with its documented 4xx status and the stable code from `ERROR_CODES`, and an unexpected exception to the `error` shape with a safe client-facing message and its own stable code; the filter builds the response DTO from the documented schema, and a bodyless response carries no envelope (C14, C5/C6/B3).
- The operation's request, success and error schemas are documented with these DTOs and `@ApiResponse`/`@ZodResponse`, or the project's established contract source; this mapping introduces no schema generator (C14).
- Delivery payload modules, where separate types are needed, use `create-order.request.ts` and `order.response.ts` (C10). They map to/from domain parameters/results; JSend envelope DTOs keep their distinct transport role.

### Composition

`infrastructure/{module}.module.ts`, never module root; no service facade. Repository factory: `{ provide: X_REPOSITORY, useFactory: (db) => new XRepository(db), inject: [DATABASE_CONNECTION] }`. Use-case factory: `{ provide: XUseCase, useFactory: (repo) => new XUseCase(repo), inject: [X_REPOSITORY] }` (C4). No `@Injectable()` on operation or repository classes.

## Imports and language conventions

Every source/test layer follows this import rule (C1): a same-directory sibling uses a relative specifier carrying the source extension (`./order.entity.ts`); every other module of the same package uses the alias mechanism this guide's reference architecture declares — tsconfig aliases (`@tasks/...`, `@shared/...`, `@database/...`), used only where the selected compiler and runtime pipeline actually resolves them, since a passing type check alone does not — or native `#`-prefixed `package.json` `imports` where the runtime resolves them without an additional resolver. Another workspace package such as `@repo/database` is a declared dependency addressed through its published `exports`, never a tsconfig alias. No specifier contains a `..` path segment. The language-level specifier mechanics — source-extension requirements, alias versus native resolution, and the direct-execution, bundling and compiled-package differences — are stated once at `.aicore/core/architecture/implementation/stacks/typescript/scripts.md` → `## Imports and language conventions`. No NestJS `NotFoundException` in repositories or operations, no root controller/module, no service facade.

### Concept-role filenames

The C10 vocabulary maps to kebab-case concepts plus dot-separated roles. This syntax table also supplies the JavaScript filename equivalent; it does not establish a reviewed JavaScript framework stack. React uses this same syntax table. Class `Order` is not renamed `OrderEntity`. The use-case row is this guide's own spelling of the C3 operation class, not a C10 vocabulary role.

| C10 role       | TypeScript                         | JavaScript filename equivalent     |
| -------------- | ---------------------------------- | ---------------------------------- |
| entity         | `order.entity.ts`                  | `order.entity.js`                  |
| value object   | `shipping-address.value-object.ts` | `shipping-address.value-object.js` |
| event          | `order-placed.event.ts`            | `order-placed.event.js`            |
| repository     | `order.repository.ts`              | `order.repository.js`              |
| port           | `clock.port.ts`                    | `clock.port.js`                    |
| use case       | `close-order.use-case.ts`          | `close-order.use-case.js`          |
| domain service | `pricing.domain-service.ts`        | `pricing.domain-service.js`        |
| policy         | `pricing.policy.ts`                | `pricing.policy.js`                |
| error          | `order-closed.error.ts`            | `order-closed.error.js`            |
| row            | `order.row.ts`                     | `order.row.js`                     |
| model          | `order.model.ts`                   | `order.model.js`                   |
| request        | `create-order.request.ts`          | `create-order.request.js`          |
| response       | `order.response.ts`                | `order.response.js`                |
| projection     | `order-summary.projection.ts`      | `order-summary.projection.js`      |
| record         | `order-snapshot.record.ts`         | `order-snapshot.record.js`         |
| query          | `order-summary.query.ts`           | `order-summary.query.js`           |

C7/C10 pure-function modules use names such as `is-order-eligible.ts` and `calculate-price.ts` (or `.js`), not invented service/entity suffixes.

## Testing and runtime boundaries

Read `.aicore/core/architecture/testing/architecture.md` and `.aicore/core/architecture/testing/stacks/typescript.md`. Testing owns operation, repository, parser, and HTTP test boundaries and concrete doubles. Runtime specs retain file routing, scope, review, after-edit gates, execution, and uncertainty procedures.

## Obligation mapping

| Obligation                    | Concrete mapping                                   | Applicability or uncovered decision                                                                                                                                                                                                                                                     |
| ----------------------------- | -------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| C1 Layers/dependencies        | Structure; Imports and language conventions        | Framework code only in infrastructure.                                                                                                                                                                                                                                                  |
| C2 Domain/ports               | Domain and ports                                   | Entities with behavior and immutable identity, Symbol ports, centralized errors.                                                                                                                                                                                                        |
| C3 Operation                  | Application operations                             | Undecorated class with interface injection.                                                                                                                                                                                                                                             |
| C4 Mapping/composition        | Domain and ports; Adapters; Composition            | Rule ownership: a business rule lives in a domain module or entity and a use case applies it (C3), while an adapter maps outside data to domain data without business rules. Static mapping plus factory providers.                                                                     |
| C5 Failures                   | Application operations; Controllers                | Null → returned error → delivery throw.                                                                                                                                                                                                                                                 |
| C6 Serialization              | Controllers                                        | JSend DTO/response edge.                                                                                                                                                                                                                                                                |
| C7 Helpers                    | Concept-role filenames                             | Pure-function modules use predicate or calculation names (C7).                                                                                                                                                                                                                          |
| C8 Domain model               | Domain and ports                                   | Private construction, replacement unions, nested protection, value classes, records and pending events.                                                                                                                                                                                 |
| C9 Repositories/transactions  | Domain and ports; Application operations; Adapters | Symbol interfaces, null lookup, projection return types, explicit replacement save and injected transaction capability.                                                                                                                                                                 |
| C10 Naming                    | Concept-role filenames; Adapters; Controllers      | Shared roles in TS/JS syntax with boundary-specific modules.                                                                                                                                                                                                                            |
| C11 Complexity level          | Applicability; Application operations              | L1/L2 impose no folder or operation form here; the class rule binds at L3 (C11).                                                                                                                                                                                                        |
| C12 Interface boundary        | Controllers; Composition                           | Controller parses, maps once, delegates and serializes; injects use cases only.                                                                                                                                                                                                         |
| C13 Interface placement       | Controllers; Structure and dependency mapping      | Controller stays in `infrastructure/`, importing no repository or adapter; an authorized independent folder is `interfaces/`.                                                                                                                                                           |
| C14 External output contracts | Controllers                                        | JSend envelope at the controller: `success` with the payload, `fail` with a stable `data.code` mapped from the domain error code, `error` with a safe message; the matching HTTP status; no envelope on a bodyless response; request, success and error schemas documented by the DTOs. |
| B1 Layout/domain              | Structure; Domain and ports; Adapters and delivery | Readonly fields, getters, null lookup; behavior, identity and the valid-instance factory are mapped by C2; canonical `infrastructure/adapters/` and `infrastructure/repositories/` placement (B1).                                                                                      |
| B2 Operation                  | Application operations                             | Null policy in operation.                                                                                                                                                                                                                                                               |
| B3 Infrastructure             | Adapters and delivery                              | Repository port, static mapper, edge factories.                                                                                                                                                                                                                                         |
| B4 Organization               | Structure and dependency mapping; Domain and ports | Aggregate-local modules, internal role growth and protected child construction.                                                                                                                                                                                                         |

## Open decisions

None identified for this mapping.
