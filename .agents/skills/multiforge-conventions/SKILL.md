---
name: multiforge-conventions
description: Project conventions for the Multiforge starter (Laravel for Rust, Inertia v3, React 19, Kumo UI, pnpm). Use before adding or changing any domain module, handler, route, Inertia page, layout, or component, and when reviewing code in this repository.
---

# Multiforge Conventions

Multiforge is a site with normal pages plus a blog CMS. It ports the PHP `multiforge-blog-starter` to Laravel for Rust, with the UI rebuilt in Cloudflare's Kumo. Follow the framework skills (`writing-laravel-rust-apps`, `inertia-frontend`, …) and `kumo-design` first; this skill adds the decisions specific to this project.

## Naming

Rust code in this project is camelCase by team decision, so it reads the same as the TypeScript frontend. `Cargo.toml` allows `non_snake_case` once for the whole crate; don't add per-item `#[allow]`s.

| What | Case | Example |
| --- | --- | --- |
| Functions, methods, variables, parameters | camelCase | `createAuthor`, `uniqueSlug`, `oldPath` |
| Modules and their files, test files | camelCase | `actions/authors/createAuthor.rs`, `viewModels/`, `tests/adminAuthors.rs` |
| Types, traits, enum variants | PascalCase | `AuthorData`, `AuthorPolicy`, `PostStatus::Published` |
| Constants and statics | SCREAMING_SNAKE_CASE | `SLUG_LOCK` |

Names that come from outside keep their own case:

- Database columns, and so model fields and typed columns (`Post::published_at`).
- Form fields and Inertia props shared with the PHP version (`website_url`, `posts_count`). A struct field that becomes a prop stays snake_case even when a local variable feeds it (`posts_count: postsCount`).
- Methods a framework trait requires (`error_page`), framework methods (`with_count`, `order_by`), and migration file names (`2026_12_06_000001_create_redirects_table.rs`).

## Domain modules (pragmatic DDD)

Code is grouped by domain, not by kind. Each domain module owns its models, policies, factories, enums, actions, and events:

| Module | Owns |
| --- | --- |
| `src/accounts/` | `User` (model, factory), first-admin `registration` |
| `src/blog/` | posts, categories, authors, media, redirects, SEO (`seo.rs`), sitemap, blog cache |
| `src/site/` | site settings and branding |
| `src/support/` | small helpers shared by several domains, such as `uniqueSlug` |

- A model, its enums, its policy, and its factory share one file (`src/blog/post.rs`), ordered model → policy → factory.
- Multi-step write operations are plain `async fn`s in `src/<domain>/actions/<resource>/`, exactly one action per file named after what it does (`actions/categories/createCategory.rs`, `updateCategory.rs`, `deleteCategory.rs`), called as `actions::categories::createCategory(..)`, never wrapper structs. They take a plain data struct defined next to the model (`CategoryData` in `blog/category.rs`), not an HTTP request type, and flush `blog::cache` when public pages change.
- No repository traits, service interfaces, or "infrastructure" layers: query models directly. The framework skill forbids speculative abstractions, and typed models already isolate SQL.
- `src/http/` is the thin HTTP layer:
  - `handlers/<area>/` (`auth/`, `settings/`, `admin/`, `blog/`): parse input, call the domain, render or redirect. No business logic.
  - `requests/<area>/`: validated form input (`#[laravel::input]`), one file per resource, with `From<Request> for <Domain>Data`. Request-dependent rules (unique ignoring the edited row) go in `ValidatesRequest::rules`.
  - `viewModels/<area>/`: the typed props of each page (`CategoryIndexPage`, `CategoryRow`), built with `From<Model>`. A page never receives a raw model.
  - `middleware/` and `toast`.
- Register new domain modules in `src/lib.rs` as `pub mod` so tests can import them.

## Handlers and pages

- Handlers use the resource verbs (`index`, `create`, `store`, `show`, `edit`, `update`, `destroy`). An action that doesn't fit becomes its own handler module (`post_previews::show`).
- Inertia page names are `area/Page`: `auth/Login`, `settings/Profile`, `admin/posts/Index`, `blog/Show`. Top-level pages are `Welcome` and `Error`.
- A page that receives domain data gets a typed view model in `src/http/viewModels/` (`#[derive(Serialize)] struct CategoryIndexPage { … }`), and the `.tsx` page declares a matching `type Props` with the same field names. A page with one or two flags may use `props! { … }`.
- Send only what the page needs; never serialize a whole model when the page needs three fields.
- Static page titles go on the route with `.with_head(Head::new().title(..))`; per-record titles use `head::merge` in the handler. Don't use Inertia's `<Head>` for titles.
- After a successful write, call `toast::success("…")` (or `toast::error`) before redirecting. The frontend shows it as a Kumo toast.

## Frontend

- Use Kumo components for everything (`@cloudflare/kumo`), and `@phosphor-icons/react` for icons. Before writing UI, check `pnpm exec kumo doc <Component>` or `node_modules/@cloudflare/kumo/ai/USAGE.md`.
- Never use raw Tailwind colors or `dark:` variants; use Kumo tokens (`bg-kumo-canvas`, `text-kumo-subtle`, `border-kumo-line`, …). Dark mode is `data-mode="dark"` on `<html>`, set by `hooks/use-appearance.ts`.
- Kumo links navigate with Inertia automatically through `LinkProvider` (`components/inertia-link.tsx`), so pass `href` to Kumo `Link`, `LinkButton`, `Sidebar.MenuButton`, and `Breadcrumbs.Link`.
- Every URL comes from `resources/js/routes.ts`. Add new routes there when you add them to `src/routes/web.rs`; never hardcode a path in a component.
- Forms use Inertia's `<Form>` with Kumo inputs and `error={errors.field}` (Kumo styles the error state itself).
- Layouts are chosen by page name in `app.tsx`: `auth/*` → `AuthLayout`, `settings/*` → `AppLayout` + `SettingsLayout`, `Welcome` and `blog/*` → `SiteLayout`, everything else → `AppLayout`. Pages pass layout props with `Page.layout = { title, description }` or `{ breadcrumbs }`.
- Reusable composition lives in `resources/js/components/` (grouped by area, like `components/admin/`); page-only types stay in the page file.
- Admin list pages use `PageHeader`, `SearchFilter`, a Kumo `Table` in a `LayerCard`, `Empty` for no rows, `ListPagination`, and `ConfirmDeleteButton`.
- Kumo `Dialog` resets vertical padding, so put the padding on a `div` inside it (`<Dialog><div className="grid gap-6 px-6 py-5">`).

## Testing

- Every behavior change gets a `#[laravel::test]` feature test in `tests/<area>.rs` (`tests/auth.rs`, `tests/settings.rs`, `tests/adminPosts.rs`, …).
- Assert pages with `assert_inertia().component(..)` and props, redirects with `route!(..)`, and side effects with fakes (`mail::fake`, `storage::fake`).

## Commands

```sh
cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test
pnpm run types:check && pnpm run check && pnpm run build
pnpm run dev            # server, queue worker, and Vite
laravel migrate         # needs PostgreSQL (DATABASE_URL in .env)
```
