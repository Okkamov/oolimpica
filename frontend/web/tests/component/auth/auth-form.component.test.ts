// @vitest-environment happy-dom
import { describe, expect, it, vi } from "vitest";
import { mount } from "@vue/test-utils";
import AuthForm from "~/components/auth/AuthForm.vue";

describe("AuthForm component", () => {
  it("renders email and password inputs with the correct test ids", () => {
    const wrapper = mount(AuthForm, {
      props: { email: "", password: "", testIdPrefix: "login" }
    });

    expect(wrapper.find('[data-testid="login-email"]').exists()).toBe(true);
    expect(wrapper.find('[data-testid="login-password"]').exists()).toBe(true);
    expect(wrapper.find('[data-testid="login-submit"]').exists()).toBe(true);
  });

  it("emits submit on form submission", async () => {
    const wrapper = mount(AuthForm, {
      props: { email: "a@b.com", password: "secret", testIdPrefix: "register" }
    });

    await wrapper.find("form").trigger("submit");
    expect(wrapper.emitted("submit")).toHaveLength(1);
  });

  it("displays an error message when provided", () => {
    const wrapper = mount(AuthForm, {
      props: {
        email: "",
        password: "",
        testIdPrefix: "login",
        errorMessage: "Bad credentials"
      }
    });

    expect(wrapper.find('[data-testid="login-error"]').text()).toBe("Bad credentials");
  });

  it("hides error element when errorMessage is empty", () => {
    const wrapper = mount(AuthForm, {
      props: { email: "", password: "", testIdPrefix: "login", errorMessage: "" }
    });

    expect(wrapper.find('[data-testid="login-error"]').exists()).toBe(false);
  });

  it("emits update:email when typing in the email field", async () => {
    const wrapper = mount(AuthForm, {
      props: { email: "", password: "", testIdPrefix: "login" }
    });

    const input = wrapper.find('[data-testid="login-email"]');
    await input.setValue("user@example.com");
    expect(wrapper.emitted("update:email")).toBeTruthy();
  });
});
