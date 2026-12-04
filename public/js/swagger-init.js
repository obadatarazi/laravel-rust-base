// Starts the vendored Swagger UI on /docs with the spec built from src/http/handlers/api/openapi.
window.addEventListener("load", function () {
  window.ui = SwaggerUIBundle({
    url: "/openapi.json",
    dom_id: "#swagger-ui",
    deepLinking: true,
    docExpansion: "list",
    displayOperationId: true,
    displayRequestDuration: true,
    defaultModelExpandDepth: 2,
    defaultModelsExpandDepth: 1,
    filter: true,
    tryItOutEnabled: true,
    persistAuthorization: true,
    presets: [SwaggerUIBundle.presets.apis],
    layout: "BaseLayout",
    onComplete: function () {
      var input = document.querySelector(".operation-filter-input, .filter-container input");
      if (input) {
        input.setAttribute(
          "placeholder",
          "Filter the operation list (not API query filters — see Options or Parameters)"
        );
      }
      if (document.querySelector(".filter-hint")) {
        return;
      }
      var filter = document.querySelector(".filter-container, .operation-filter-input");
      if (!filter) {
        return;
      }
      var hint = document.createElement("p");
      hint.className = "filter-hint";
      hint.textContent =
        "This box filters the operation list. API query filters (page, limit, sort, search, …) are under each GET list → Parameters, and their types come from GET /api/options/examples.";
      var parent = filter.closest ? filter.closest(".filter-container") || filter.parentElement : filter.parentElement;
      if (parent && parent.parentElement) {
        parent.parentElement.insertBefore(hint, parent.nextSibling);
      }
    },
  });
});
