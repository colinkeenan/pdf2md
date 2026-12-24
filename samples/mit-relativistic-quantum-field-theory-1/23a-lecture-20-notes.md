<!-- pdf2md:added -->
[← Lecture 19 Notes](22a-lecture-19-notes.md) · [Contents](00-contents.md) · [Lecture 20: transcript](23-lecture-20-maxwell-theory-and-its-canonical-quantization.md) · [Lecture 21 Notes →](24a-lecture-21-notes.md)

---

# Lecture 20 Notes

<sup>Lecture 20 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=TnEf7LR1unM), the text between them is rewritten from the [transcript](23-lecture-20-maxwell-theory-and-its-canonical-quantization.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-20-apr-24-2023"></a>Lecture 20 (Apr. 24, 2023)

_Maxwell theory and its canonical quantization: gauge symmetry and redundant degrees of freedom, the classical theory in the Coulomb gauge and in the Lorentz gauge, fixing the Lorentz gauge at the level of the action, subtleties of the quantization, canonical quantization in the Coulomb gauge, polarization vectors and single-photon states, the starting point in the Lorentz gauge._

<a id="s-20-1"></a>

## 20.1 The Classical Maxwell Theory

<sup>[▶ 0:11](https://www.youtube.com/watch?v=TnEf7LR1unM&t=11s)</sup>

In the last lecture we concluded the discussion of fermions. One piece is still missing before we can talk about quantum electrodynamics: how to quantize the Maxwell field, that is, how to get the photon. This is a short chapter (on the board: Chapter 5, "Maxwell field"), which should take two lectures. We first recall some aspects of the classical Maxwell theory (Section 5.1 on the board) and then discuss its quantization (Section 5.2).

The Lagrangian density of the classical Maxwell theory is

<a id="eq-20.1"></a>

```math
\mathcal{L} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} - A_{\mu} j^{\mu} , \qquad \text{(20.1)}
```

where

<a id="eq-20.2"></a>

```math
F_{\mu \nu} = \partial_{\mu} A_{\nu} - \partial_{\nu} A_{\mu} \qquad \text{(20.2)}
```

and $`j^{\mu}`$ is the electromagnetic current. The equations of motion that follow from this Lagrangian density are the Maxwell equations,

<a id="eq-20.3"></a>

```math
\partial_{\nu} F^{\mu \nu} = - j^{\mu} , \qquad \text{(20.3)}
```

the familiar equations of classical electrodynamics. Now act with $`\partial_{\mu}`$ on both sides. Since $`F^{\mu \nu}`$ is antisymmetric by definition, the left-hand side is automatically zero:

<a id="eq-20.4"></a>

```math
0 = \partial_{\mu} \partial_{\nu} F^{\mu \nu} = - \partial_{\mu} j^{\mu} \qquad \Longrightarrow \qquad \partial_{\mu} j^{\mu} = 0 . \qquad \text{(20.4)}
```

So, by consistency, the current that appears on the right-hand side of the Maxwell equations has to be conserved. Otherwise the equations are not consistent.

<a id="s-20-2"></a>

## 20.2 Gauge Symmetry

<sup>[▶ 3:20](https://www.youtube.com/watch?v=TnEf7LR1unM&t=200s)</sup>

Another important feature of the Maxwell theory is its gauge symmetry. Both the Maxwell action $`S = \int d^{4}x \, \mathcal{L}`$ and the equations of motion are invariant under the transformation

<a id="eq-20.5"></a>

```math
A_{\mu} \to A_{\mu}' = A_{\mu} + \partial_{\mu} \lambda ( x ) , \qquad \text{(20.5)}
```

where $`\lambda ( x )`$ is an arbitrary function of the spacetime coordinates. This is easy to check. Under [(20.5)](#eq-20.5), $`F_{\mu \nu}`$ does not change: the contributions of $`\partial_{\mu} \lambda`$ to the two terms of [(20.2)](#eq-20.2) cancel each other. The equations of motion [(20.3)](#eq-20.3) are then invariant, because $`F^{\mu \nu}`$ does not change and $`j^{\mu}`$ does not transform. In the action, the first term of [(20.1)](#eq-20.1) is invariant for the same reason. The second term naively does change, by $`- \partial_{\mu} \lambda \, j^{\mu}`$; but under the integral we can integrate by parts, and since $`j^{\mu}`$ is conserved,

<a id="eq-20.6"></a>

```math
\delta S = - \int d^{4}x \, \partial_{\mu} \lambda \, j^{\mu} = \int d^{4}x \, \lambda \, \partial_{\mu} j^{\mu} = 0 . \qquad \text{(20.6)}
```

So the action is invariant.

This symmetry is a little different from the symmetries we have discussed before, because the transformation parameter $`\lambda ( x )`$ is an arbitrary function of the spacetime coordinates. For the symmetries we met previously, the transformation parameters were constants, independent of the spacetime coordinates. For this reason [(20.5)](#eq-20.5) is called a **local symmetry**, or, for historical reasons, a **gauge symmetry**, in contrast to the **global symmetries** encountered before, whose transformation parameters are spacetime-independent.

Even though both are symmetries, gauge symmetries and global symmetries have very different physical interpretations. A global symmetry is a genuine symmetry: that a theory is translation invariant means that what happens here in Boston is the same as what happens in Washington, DC. A local symmetry is very different:

**The presence of a gauge symmetry implies that the system has redundant degrees of freedom.**

A cartoon illustrates this point (Figure 20.1). The space of all $`A_{\mu}`$ is of course an infinite-dimensional space, but imagine that the blackboard is this space. Start from one $`A_{\mu}`$ and make the transformations [(20.5)](#eq-20.5) with all possible $`\lambda ( x )`$: this traces out a line through that point, the space of the $`\lambda ( x )`$, on which different points correspond to different choices of the function $`\lambda`$. (Really this line, too, is an infinite-dimensional space, since $`\lambda`$ can be an arbitrary function.) Starting from an $`A_{\mu}`$ that is not on this line, one gets a different line. Each of these lines is called an **orbit of gauge transformations**; the points of an orbit are parametrized by $`\lambda ( x )`$.

![Figure 20.1](images/notes-lec20-fig1.svg)

_Figure 20.1: The space of_ $`A_{\mu}`$ _drawn as a plane. The steep lines, along which_ $`\lambda ( x )`$ _varies, are orbits of gauge transformations; a line that crosses each orbit once is a section, a choice of gauge, and physics only depends on a section (board at ▶ 14:00)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 14:00](images/notes-lec20-fig1.png)

</details>

That the physics is invariant under the transformation means that the physics for one choice of $`A_{\mu}`$ on an orbit is the same as for any other choice on the same orbit: all points of an orbit describe the same physics. There are many orbits. In each orbit we can choose a representative point, and the physics depends only on a cross-section of all the orbits.

The function $`\lambda`$ can be viewed as a scalar field on spacetime. That we can choose it arbitrarily means: **there is one scalar degree of freedom, parametrized by $`\lambda ( x )`$, which is redundant**, since all points of an orbit carry exactly the same physics.

A choice of section is called a **choice of gauge**. As you remember from classical electromagnetism, the physical quantities are all independent of this choice. When we solve the Maxwell equations, we typically choose such a section (we fix a gauge) and solve the equations within that gauge, so that there are no redundant degrees of freedom any more. Often the gauge is chosen so as to simplify the task of solving the equations. There are two common examples.

<a id="s-20-3"></a>

## 20.3 The Coulomb Gauge

<sup>[▶ 14:25](https://www.youtube.com/watch?v=TnEf7LR1unM&t=865s)</sup>

In the Coulomb gauge one requires the spatial components of $`A_{\mu}`$ to satisfy

<a id="eq-20.7"></a>

```math
\nabla \cdot \vec{A} = 0 . \qquad \text{(20.7)}
```

Here and below we use the notation

<a id="eq-20.8"></a>

```math
A_{\mu} = ( \phi , \vec{A} ) , \qquad j^{\mu} = ( \rho , \vec{j} ) , \qquad \text{(20.8)}
```

with $`\rho`$ the charge density and $`\vec{j}`$ the electric current. In this gauge the Maxwell equations [(20.3)](#eq-20.3) simplify. Looking at the different components (we do not go into the details), one finds that the time component becomes the Poisson equation, and the spatial components a wave equation with a source:

<a id="eq-20.9"></a>

```math
\nabla^{2} \phi = - \rho , \qquad \partial_{\mu} \partial^{\mu} \vec{A} = \vec{j} - \nabla \partial_{t} \phi . \qquad \text{(20.9)}
```

> [!NOTE]
> **Note by Claude.** The components, which the lecture does not write out: with [(20.8)](#eq-20.8) and the metric $`( - , + , + , + )`$, $`F^{i 0} = \partial_{t} A_{i} - \partial_{i} \phi`$ and $`F^{i j} = \partial_{i} A_{j} - \partial_{j} A_{i}`$. Before any gauge is chosen, the $`\mu = 0`$ component of [(20.3)](#eq-20.3) is $`\nabla^{2} \phi - \partial_{t} ( \nabla \cdot \vec{A} ) = - \rho`$, and the $`\mu = i`$ components are $`\partial_{\mu} \partial^{\mu} \vec{A} - \nabla ( \nabla \cdot \vec{A} ) = \vec{j} - \nabla \partial_{t} \phi`$, where $`\partial_{\mu} \partial^{\mu} = - \partial_{t}^{2} + \nabla^{2}`$. With $`\nabla \cdot \vec{A} = 0`$ these are [(20.9)](#eq-20.9).

Let us recall the physics encoded in these equations.

1. **$`\phi`$ is not dynamical.** The first equation of [(20.9)](#eq-20.9) lets us use the charge distribution $`\rho`$ to solve for the scalar potential $`\phi`$. But this equation does not involve time derivatives. So $`\phi`$ is not dynamical: it is determined by $`\rho`$ instantly. The configuration of $`\phi`$ at a given time is determined by the configuration of $`\rho`$ at exactly that time, and there is no dynamics in $`\phi`$ itself.

2. **$`\vec{A}`$ is transverse.** To see what the Coulomb gauge condition means, go to momentum space. After a Fourier transform, [(20.7)](#eq-20.7) becomes

<a id="eq-20.10"></a>

```math
\vec{k} \cdot \vec{A} = 0 : \qquad \text{(20.10)}
```

the component of $`\vec{A}`$ parallel to the spatial momentum is zero, and $`\vec{A}`$ only has components perpendicular to it. In general we can separate $`\vec{A}`$ into a longitudinal and a transverse part,

<a id="eq-20.11"></a>

```math
A_{i} = A_{i}^{L} + A_{i}^{T} , \qquad A_{i}^{L} \propto k_{i} , \qquad A_{i}^{T} k_{i} = 0 , \qquad \text{(20.11)}
```

where in Fourier space the longitudinal part is the component proportional to $`\vec{k}`$ and the transverse part is orthogonal to $`\vec{k}`$. The Coulomb gauge means that the longitudinal part is zero:

<a id="eq-20.12"></a>

```math
\vec{A} = \vec{A}^{T} . \qquad \text{(20.12)}
```

Combining the two features, how many dynamical degrees of freedom does the Maxwell theory have? Two: $`\phi`$ is not dynamical, so we do not care about it; the longitudinal part of $`\vec{A}`$ is zero; and the transverse part, being perpendicular to the momentum direction, has two independent components. So there are only **two transverse dynamical degrees of freedom**. Classically these are just the two independent polarizations of an electromagnetic wave.

The Coulomb gauge is very convenient and widely used, in particular in non-relativistic situations, which do not involve very high velocities. But it is not perfect. Its **drawback** is that **manifest Lorentz covariance is lost**. The Maxwell equations are manifestly Lorentz covariant, but the condition [(20.7)](#eq-20.7) certainly is not: it is not the same in different frames. One consequence is that $`\phi`$ is determined instantaneously. In a relativistic theory everything should propagate at no more than the speed of light, so there cannot be such an instant action at a distance. It is an artifact of the Coulomb gauge, not a property of the underlying physics. So **causality is not manifest** in this gauge. But remember that $`\phi`$ itself is not physically observable, so it is acceptable for $`\phi`$ to respond instantly; the electric and magnetic fields are, of course, causal. This is why the Coulomb gauge is mostly suitable for situations involving low velocities.

From the questions:

- Writing the time component of $`A_{\mu}`$ (with the index down) as $`+ \phi`$ in [(20.8)](#eq-20.8) is a convention; one could as well call it $`- \phi`$.
- The Coulomb gauge does not break causality. Causality is only not manifest, because $`\phi`$ is not directly observable. With a Lorentz-invariant gauge condition, covariance is manifest; this is the next example.

<a id="s-20-4"></a>

## 20.4 The Lorentz Gauge

<sup>[▶ 25:35](https://www.youtube.com/watch?v=TnEf7LR1unM&t=1535s)</sup>

In relativistic situations one often uses the Lorentz gauge instead, which is defined by

<a id="eq-20.13"></a>

```math
\partial_{\mu} A^{\mu} = 0 . \qquad \text{(20.13)}
```

This equation is covariant, because the indices are contracted, so Lorentz covariance is manifest. In this gauge the Maxwell equations [(20.3)](#eq-20.3) become very simple:

<a id="eq-20.14"></a>

```math
\partial_{\mu} \partial^{\mu} A^{\nu} = j^{\nu} . \qquad \text{(20.14)}
```

This equation is indeed covariant: the derivatives are contracted, and both sides carry one index. It is something we are familiar with. It looks like four independent massless scalar fields, each of them with a source, which is the situation you have seen in [problem set 4](45-problem-set-4.md), where a scalar field is coupled to a source. Each component $`A^{\nu}`$ is sourced by $`j^{\nu}`$. Of course the four are not really independent, because we still have the gauge condition [(20.13)](#eq-20.13). The gauge condition is compatible with [(20.14)](#eq-20.14): acting with $`\partial_{\nu}`$ on both sides, the left-hand side is zero by the gauge condition and the right-hand side is zero by current conservation.

So the Lorentz gauge is very convenient: it gives seemingly decoupled equations for the different components of $`A^{\mu}`$. Two remarks.

**20.4.1 Residual Gauge Freedom**

<sup>[▶ 27:55](https://www.youtube.com/watch?v=TnEf7LR1unM&t=1675s)</sup>

The Lorentz gauge also suffers from an inconvenience: **it does not fix the gauge freedom completely.** There is some residual gauge symmetry left. The transformation

<a id="eq-20.15"></a>

```math
A_{\mu} \to A_{\mu} + \partial_{\mu} \lambda \qquad \text{with} \qquad \partial_{\mu} \partial^{\mu} \lambda = 0 \qquad \text{(20.15)}
```

preserves the condition [(20.13)](#eq-20.13).

> [!NOTE]
> **Note by Claude.** On the board the function in [(20.15)](#eq-20.15) is called $`\phi`$. Since $`\phi`$ is also the name of the time component of $`A_{\mu}`$ in this lecture, these notes write $`\lambda`$, as in [(20.5)](#eq-20.5) and as in [problem set 11](59-problem-set-11.md), equation (22).

Compare this with the full gauge freedom [(20.5)](#eq-20.5). There, $`\lambda`$ is an arbitrary function; viewing it as a scalar field, it is a field with no constraint at all, an arbitrary off-shell scalar field. After fixing the Lorentz gauge there is still some gauge freedom, and the equation $`\partial_{\mu} \partial^{\mu} \lambda = 0`$ is the equation of motion of a massless scalar field. So what remains after fixing the Lorentz gauge is the freedom of an **on-shell massless scalar field**.

<a id="s-20-4-2"></a>

**20.4.2 Fixing the Lorentz Gauge at the Level of the Action**

<sup>[▶ 31:12](https://www.youtube.com/watch?v=TnEf7LR1unM&t=1872s)</sup>

The second remark concerns how we will treat the Lorentz gauge when we quantize. One way to fix the gauge is in the equations of motion: wherever $`\partial_{\mu} A^{\mu}`$ appears, set it to zero. But we can also impose the Lorentz gauge at the level of the action, as follows. Consider a new Lagrangian, obtained from the previous one by adding a term:

<a id="eq-20.16"></a>

```math
\mathcal{L}_{\xi} = \mathcal{L} - \frac{\xi}{2} ( \partial_{\mu} A^{\mu} )^{2} , \qquad \text{(20.16)}
```

where $`\xi`$ is an arbitrary constant. The equations of motion of this new theory are

<a id="eq-20.17"></a>

```math
\partial^{2} A^{\mu} + ( \xi - 1 ) \, \partial^{\mu} \partial_{\nu} A^{\nu} = j^{\mu} , \qquad \text{(20.17)}
```

where $`\partial^{2}`$ just means $`\partial_{\nu} \partial^{\nu}`$; the term with $`\xi`$ comes from the new term in the Lagrangian. Now act with $`\partial_{\mu}`$ on both sides. Since the current is conserved, and the two terms on the left combine, we find

<a id="eq-20.18"></a>

```math
\partial^{2} ( \partial_{\mu} A^{\mu} ) = 0 . \qquad \text{(20.18)}
```

We can now enforce the Lorentz gauge [(20.13)](#eq-20.13) **by imposing boundary conditions such that this equation only has the trivial solution**, $`\partial_{\mu} A^{\mu} = 0`$. This is equivalent to having imposed the Lorentz gauge. The nice thing about this approach is that the gauge is treated at the level of the action. We will see the advantage later: in the quantum theory the action is very important, in particular when we do the path integral.

For general $`\xi`$ the equation [(20.17)](#eq-20.17) is more complicated than [(20.14)](#eq-20.14). But **$`\xi = 1`$ is particularly simple**: the second term of [(20.17)](#eq-20.17) is then zero, and the new Lagrangian gives exactly the same equations of motion as if we had imposed the Lorentz gauge in the equations of motion. There is a reason for this. For $`\xi = 1`$ the added term cancels against some of the terms in $`\mathcal{L}`$, and the Lagrangian becomes

<a id="eq-20.19"></a>

```math
\xi = 1 : \qquad \mathcal{L}_{\xi = 1} = - \frac{1}{2} \partial_{\mu} A^{\nu} \, \partial^{\mu} A_{\nu} - j_{\mu} A^{\mu} . \qquad \text{(20.19)}
```

So even at the level of the action it looks as if we had four decoupled massless scalar fields.

> [!NOTE]
> **Note by Claude.** The cancellation holds up to a total derivative, which changes neither the action nor the equations of motion. From [(20.2)](#eq-20.2), $`- \tfrac{1}{4} F_{\mu \nu} F^{\mu \nu} = - \tfrac{1}{2} \partial_{\mu} A_{\nu} \partial^{\mu} A^{\nu} + \tfrac{1}{2} \partial_{\mu} A_{\nu} \partial^{\nu} A^{\mu}`$, and $`\partial_{\mu} A_{\nu} \partial^{\nu} A^{\mu} = ( \partial_{\mu} A^{\mu} )^{2} + \partial_{\mu} ( A_{\nu} \partial^{\nu} A^{\mu} - A^{\mu} \partial_{\nu} A^{\nu} )`$. The first term on the right is what the added term $`- \tfrac{1}{2} ( \partial_{\mu} A^{\mu} )^{2}`$ cancels.

From the questions:

- The boundary conditions that make $`\partial_{\mu} A^{\mu} = 0`$ the only solution of [(20.18)](#eq-20.18) will be touched on when we quantize, where this feature becomes very important, and are worked out in detail in [problem set 11](59-problem-set-11.md).
- Classically it makes no difference whether the gauge is fixed at the level of the action or later, in the equations of motion. Quantum mechanically we always want to do it at the level of the action; in the path integral this is easier.
- The new Lagrangian contains an extra constant, $`\xi`$, but the physics should not depend on it.

<a id="s-20-5"></a>

## 20.5 Quantization of the Maxwell Theory: Subtleties

<sup>[▶ 40:10](https://www.youtube.com/watch?v=TnEf7LR1unM&t=2410s)</sup>

This was a quick review of the classical story. Now we discuss how to quantize the theory. As before, we first do the standard canonical quantization, in which we write down the most general solution of the operator equations, and afterwards we discuss the path integral. The path integral is convenient for treating interactions; the canonical approach is convenient for understanding what the physical degrees of freedom are and what is going on physically.

For simplicity we forget about $`j^{\mu}`$, which plays no role in the quantization of the Maxwell theory itself, and consider

<a id="eq-20.20"></a>

```math
\mathcal{L} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} . \qquad \text{(20.20)}
```

This Lagrangian is quadratic in $`A_{\mu}`$, so it is what we call a **free theory**. In the absence of sources (charge or current densities) the Maxwell theory has no self-interaction: the photon is free.

Nevertheless, the quantization of this theory is subtle, for two reasons.

1. **Gauge symmetry.** Because of the gauge symmetry there are redundant degrees of freedom, which are unphysical. **We should quantize only the physical degrees of freedom.** This is much more subtle at the quantum level than at the classical level. Classically we just fix the gauge, and that is it. But at the quantum level things fluctuate, and we have to make sure that the fluctuations we look at are physical fluctuations and not fluctuations of the unphysical degrees of freedom. This subtlety is conceptual.

2. **No momentum for $`A_{0}`$.** The second subtlety is more technical. $`F_{\mu \nu}`$ is antisymmetric, while $`\partial_{0} A_{0}`$ is symmetric in its two indices, so there is no $`\partial_{0} A_{0}`$ term: $`\mathcal{L}`$ does not contain the time derivative of $`A_{0}`$. The momentum conjugate to $`A_{0}`$ is therefore identically zero,

<a id="eq-20.21"></a>

```math
\pi^{0} = \frac{\partial \mathcal{L}}{\partial \dot{A}_{0}} = 0 . \qquad \text{(20.21)}
```

This is a **constraint equation**: it does not express the canonical momentum in terms of $`\dot{A}_{0}`$, or of the time derivative of anything. To treat it properly one has to use constrained quantization. We met the same situation for the Dirac theory, where we avoided constrained quantization by a trick. We do the same here: we will not deal with constrained quantization directly, but use a trick to go around the issue.

The canonical momentum conjugate to $`A_{i}`$ (the dot is the time derivative) is

<a id="eq-20.22"></a>

```math
\pi^{i} = \frac{\partial \mathcal{L}}{\partial \dot{A}_{i}} = - F^{0 i} = E^{i} , \qquad E_{i} = \partial_{0} A_{i} - \partial_{i} A_{0} , \qquad \text{(20.22)}
```

which is just the electric field.

With these warnings, we proceed to quantize the theory. As said, we want to quantize only on a cross-section of the orbits, not the unphysical degrees of freedom. So we have to fix the gauge.

<a id="s-20-6"></a>

## 20.6 Quantization in the Coulomb Gauge

<sup>[▶ 48:43](https://www.youtube.com/watch?v=TnEf7LR1unM&t=2923s)</sup>

**20.6.1 The Equations**

The Coulomb gauge is conceptually simple. We follow the same strategy as before: first find the most general classical solution, then turn it into the quantum operator solution. In the absence of sources, the two equations [(20.9)](#eq-20.9) and the gauge condition [(20.7)](#eq-20.7) are

<a id="eq-20.23"></a>

```math
\nabla^{2} \phi = 0 , \qquad \partial_{\mu} \partial^{\mu} A_{i} = - \partial_{i} \partial_{0} \phi , \qquad \nabla \cdot \vec{A} = 0 \;\; \Rightarrow \;\; A_{i} = A_{i}^{T} . \qquad \text{(20.23)}
```

In this gauge we do not have the problem of constrained quantization, because $`\phi`$ is not a dynamical variable, and we do not have to worry about quantizing it. In fact, the first equation is a so-called elliptic equation. If we impose the boundary condition that $`\phi`$ goes to zero at spatial infinity, it has only the solution that is identically zero. So we can just set $`\phi = 0`$, and the equation for $`A_{i}`$ becomes very simple:

<a id="eq-20.24"></a>

```math
\phi = 0 , \qquad \partial_{\mu} \partial^{\mu} A_{i}^{T} = 0 . \qquad \text{(20.24)}
```

This is just the equation of a massless scalar field, except that $`A_{i}`$ has to be transverse. When we quantize, all of these are to be read as operator equations. In particular, $`A_{i}`$ as an operator has only a transverse component.

**20.6.2 The Canonical Commutation Relations**

<sup>[▶ 51:51](https://www.youtube.com/watch?v=TnEf7LR1unM&t=3111s)</sup>

The first step of the quantization is to write down the canonical commutation relations. Following the usual rule we would impose $`[ A_{i} , \pi_{j} ] = i \delta_{i j}`$, which in the present context, written carefully with [(20.22)](#eq-20.22), is

<a id="eq-20.25"></a>

```math
[ A_{i} ( t , \vec{x} ) , E^{j} ( t , \vec{x}' ) ] = i \, \delta_{i}^{j} \, \delta ( \vec{x} - \vec{x}' ) . \qquad \text{(20.25)}
```

**This is wrong.** The naive canonical commutation relation is incompatible with the gauge condition $`\nabla \cdot \vec{A} = 0`$. To see this, act with $`\partial_{i}`$ (the derivative with respect to $`\vec{x}`$) on [(20.25)](#eq-20.25):

<a id="eq-20.26"></a>

```math
[ \nabla \cdot \vec{A} ( t , \vec{x} ) , E^{j} ( t , \vec{x}' ) ] \propto \partial_{j} \delta^{( 3 )} ( \vec{x} - \vec{x}' ) \neq 0 . \qquad \text{(20.26)}
```

The right-hand side is not zero; it is a derivative of the delta function. But the left-hand side should be zero, since $`\nabla \cdot \vec{A} = 0`$ is an operator equation. We have a contradiction, so [(20.25)](#eq-20.25) cannot be right.

> [!NOTE]
> **Note by Claude.** On the board the right-hand side of [(20.26)](#eq-20.26) reads $`\propto \partial_{i} \delta^{( 3 )} ( \vec{x} - \vec{x}' )`$. The index $`i`$ of [(20.25)](#eq-20.25) is summed over when the divergence is taken, and the index that remains is the $`j`$ of $`E^{j}`$: the right-hand side is $`i \, \partial_{j} \delta^{( 3 )} ( \vec{x} - \vec{x}' )`$.

The reason is simple. The equation [(20.25)](#eq-20.25) has three components: it also includes the longitudinal degree of freedom. But we said that $`A_{i}`$ can only be transverse. So we should not include the longitudinal part, and should only look at $`A_{i}^{T}`$ and its conjugate momentum, which we call $`\pi_{j}^{T}`$:

<a id="eq-20.27"></a>

```math
[ A_{i}^{T} ( t , \vec{x} ) , \pi_{j}^{T} ( t , \vec{x}' ) ] = i \, \delta_{i j} \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) , \qquad \text{(20.27)}
```

where the momentum conjugate to the transverse $`A_{i}`$ is just its time derivative,

<a id="eq-20.28"></a>

```math
\pi_{i}^{T} = \partial_{0} A_{i}^{T} . \qquad \text{(20.28)}
```

You can convince yourself of this starting from [(20.22)](#eq-20.22): in $`E_{i} = \partial_{0} A_{i} - \partial_{i} A_{0}`$ the second part is zero because $`\phi = 0`$, and then one takes $`A_{i}`$ to be transverse.

But [(20.27)](#eq-20.27) is still not correct: its left-hand side is transverse, and its right-hand side is not. So instead of $`\delta_{i j}`$ we have to put a transverse projector on the right-hand side:

<a id="eq-20.29"></a>

```math
[ A_{i}^{T} ( t , \vec{x} ) , \pi_{j}^{T} ( t , \vec{x}' ) ] = i \, P_{i j}^{T} \, \delta^{( 3 )} ( \vec{x} - \vec{x}' ) . \qquad \text{(20.29)}
```

Here $`P_{i j}^{T}`$ is the **transverse projector**: acting on $`A_{j}`$, it projects onto the transverse part,

<a id="eq-20.30"></a>

```math
P_{i j}^{T} A_{j} = A_{i}^{T} . \qquad \text{(20.30)}
```

Now [(20.29)](#eq-20.29) is a consistent equation. The transverse projector is easy to write down in momentum space; in coordinate space it is a little awkward. Formally, in coordinate space,

<a id="eq-20.31"></a>

```math
P_{i j}^{T} = \delta_{i j} - \frac{\partial_{i} \partial_{j}}{\nabla^{2}} . \qquad \text{(20.31)}
```

One understands this expression by going to momentum space: there $`\partial_{i} \partial_{j}`$ becomes $`k_{i} k_{j}`$ and $`\nabla^{2}`$ becomes $`\vec{k}^{2}`$ (each with a minus sign), so that the projector is $`\delta_{i j} - k_{i} k_{j} / \vec{k}^{2}`$. The coordinate-space expression [(20.31)](#eq-20.31) is defined as the Fourier transform of the momentum-space expression; one can check formally that it works.

[(20.29)](#eq-20.29) is our canonical commutation relation. With it we quantize only the physical, transverse degrees of freedom, and we do not worry about anything else.

From the questions:

- Why use the Coulomb gauge for the quantization, given what was said about causality? The Coulomb gauge does not violate causality; causality is only not manifest. "Manifest" means that at every step one sees that the property is preserved; "not manifest" means that one has to check it. The equation [(20.14)](#eq-20.14) is covariant by inspection, without any check. For the theory in the Coulomb gauge one cannot see this by inspection, but the theory is in fact covariant; the way to check is to look at observable quantities, and $`\phi`$ is not one. The Coulomb gauge is a convenient gauge to use, also quantum mechanically.
- The canonical momentum $`\pi^{i} = E^{i}`$ has nothing to do with the momentum carried by the electromagnetic field (the one built from $`\vec{E} \times \vec{B}`$). The first is the canonical momentum conjugate to the field; the second is the spacetime momentum of the field, the analog of the Noether charge. As in the scalar case, there are two different momenta.
- The $`1 / \nabla^{2}`$ in [(20.31)](#eq-20.31) is the inverse of the Laplacian. It is a formal notation, which stands for the Fourier transform of the momentum-space expression. The term $`\partial_{i} \partial_{j} A_{j} / \nabla^{2}`$ is the longitudinal part of $`\vec{A}`$; taking the divergence of $`P_{i j}^{T} A_{j}`$, the $`\nabla^{2}`$ upstairs cancels the one downstairs and the result is zero, so what is left is the transverse part.

**20.6.3 The Mode Expansion**

<sup>[▶ 1:03:27](https://www.youtube.com/watch?v=TnEf7LR1unM&t=3807s)</sup>

The transverse part satisfies the standard equation of motion of a massless field, [(20.24)](#eq-20.24), so we can immediately write down its most general expansion, as we did for the scalar field. There we had $`a_{\vec{k}} \, e^{i k \cdot x} + a_{\vec{k}}^{\dagger} \, e^{- i k \cdot x}`$. The only difference is that $`A_{i}^{T}`$ has two independent components, so that there are two independent solutions for each $`\vec{k}`$. We parametrize them by polarization vectors:

<a id="eq-20.32"></a>

```math
A_{i}^{T} ( x ) = \int \frac{d^{3} \vec{k}}{( 2 \pi )^{3}} \frac{1}{\sqrt{2 \omega_{\vec{k}}}} \sum_{r = 1}^{2} \epsilon_{i}^{( r )} \left[ a_{\vec{k}}^{( r )} \, e^{i k \cdot x} + ( a_{\vec{k}}^{( r )} )^{\dagger} \, e^{- i k \cdot x} \right] , \qquad \omega_{\vec{k}} = | \vec{k} | , \qquad \text{(20.32)}
```

with the frequency of a massless field. The vectors $`\epsilon_{i}^{( 1 )}`$ and $`\epsilon_{i}^{( 2 )}`$ are a basis of transverse vectors; one can think of $`\epsilon_{i}^{( r )}`$ as the polarization associated with $`a_{\vec{k}}^{( r )}`$. Since $`A_{i}`$ has to be transverse, they satisfy by definition

<a id="eq-20.33"></a>

```math
\epsilon_{i}^{( r )} k_{i} = 0 , \qquad \epsilon_{i}^{( r )} \epsilon_{i}^{( s )} = \delta_{r s} , \qquad r , s = 1 , 2 , \qquad \text{(20.33)}
```

where the second equation says that we choose them orthonormal. They depend on $`\vec{k}`$, because they have to be orthogonal to the spatial momentum. Two independent transverse vectors, summed over, give the projection operator:

<a id="eq-20.34"></a>

```math
\sum_{r = 1}^{2} \epsilon_{i}^{( r )} \epsilon_{j}^{( r )} = P_{i j}^{T} ( \vec{k} ) = \delta_{i j} - \frac{k_{i} k_{j}}{\vec{k}^{2}} , \qquad \text{(20.34)}
```

which is the momentum-space version of [(20.31)](#eq-20.31). The second equation of [(20.33)](#eq-20.33) is the orthogonality condition, and [(20.34)](#eq-20.34) is the completeness condition.

Inserting the expansion [(20.32)](#eq-20.32) into the commutation relation [(20.29)](#eq-20.29), one finds the commutation relations between $`a`$ and $`a^{\dagger}`$. As one would expect, they are the standard ones:

<a id="eq-20.35"></a>

```math
[ a_{\vec{k}}^{( r )} , ( a_{\vec{k}'}^{( s )} )^{\dagger} ] = \delta^{r s} \, ( 2 \pi )^{3} \delta^{( 3 )} ( \vec{k} - \vec{k}' ) , \qquad r , s = 1 , 2 , \qquad \text{(20.35)}
```

and the other commutators are zero.

**20.6.4 The Hilbert Space**

<sup>[▶ 1:10:05](https://www.youtube.com/watch?v=TnEf7LR1unM&t=4205s)</sup>

The Hilbert space is obtained as before. We specify the vacuum by requiring that it is annihilated by all the $`a_{\vec{k}}^{( r )}`$,

<a id="eq-20.36"></a>

```math
a_{\vec{k}}^{( r )} | 0 \rangle = 0 \qquad \forall \, \vec{k} , \; r . \qquad \text{(20.36)}
```

The single-particle states are

<a id="eq-20.37"></a>

```math
( a_{\vec{k}}^{( r )} )^{\dagger} | 0 \rangle \propto | \vec{k} , \vec{\epsilon}^{\, ( r )} \rangle . \qquad \text{(20.37)}
```

Such a state describes a **single photon** with momentum $`\vec{k}`$ and polarization vector $`\vec{\epsilon}^{\, ( r )}`$. Remember that $`\vec{\epsilon}^{\, ( r )}`$ is a transverse vector, and that there are two independent ones.

From the questions: the state $`| \vec{k} , \vec{\epsilon}^{\, ( r )} \rangle`$ should carry a normalization factor, such as the $`\sqrt{2 \omega_{\vec{k}}}`$ of the scalar field; this is why [(20.37)](#eq-20.37) is written as a proportionality.

**20.6.5 Summary**

<sup>[▶ 1:12:10](https://www.youtube.com/watch?v=TnEf7LR1unM&t=4330s)</sup>

This concludes the quantization in the Coulomb gauge, which is conceptually simple.

- **Advantage:** we directly quantize the physical degrees of freedom. The unphysical degree of freedom $`\phi`$ is automatically equal to zero. The longitudinal part of $`\vec{A}`$ we throw away by hand, by promoting the Coulomb gauge condition to an operator equation and solving it. What is left is the transverse part, which we quantize as a free massless field.
- **Drawback:** the quantization is not manifestly Lorentz covariant.

<a id="s-20-7"></a>

## 20.7 Quantization in the Lorentz Gauge: The Starting Point

<sup>[▶ 1:14:00](https://www.youtube.com/watch?v=TnEf7LR1unM&t=4440s)</sup>

The Coulomb gauge and the Lorentz gauge are the two most commonly used gauges. They are also two representative gauges: quantizing in them involves completely different procedures, and contrasting what happens in the Coulomb gauge with what happens in the Lorentz gauge is very instructive. So we consider just these two cases.

In the Lorentz gauge we use a somewhat different strategy, for two reasons: solving the gauge condition is more difficult, and there is a residual gauge freedom. Instead of solving the gauge condition, we start with the action of [Section 20.4.2](#s-20-4-2), which, as we said, can classically be used to fix the Lorentz gauge. For $`\xi = 1`$ it becomes

<a id="eq-20.38"></a>

```math
\mathcal{L} = - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} - \frac{\xi}{2} ( \partial_{\mu} A^{\mu} )^{2} = - \frac{1}{2} \partial_{\mu} A_{\nu} \, \partial^{\mu} A^{\nu} \qquad ( \xi = 1 ) . \qquad \text{(20.38)}
```

(An aside on the Coulomb gauge: once one has the expansion [(20.32)](#eq-20.32), the commutation relations [(20.35)](#eq-20.35) and the completeness relation [(20.34)](#eq-20.34), one can find any correlation function of $`A`$. The two-point functions, the Feynman propagator and the retarded propagator, can all be found explicitly.)

The theory [(20.38)](#eq-20.38) we know how to quantize; for $`\xi = 1`$ it is particularly simple. It is just four decoupled massless scalar fields. We can straightforwardly write down the canonical momentum,

<a id="eq-20.39"></a>

```math
\pi^{\nu} = \frac{\partial \mathcal{L}}{\partial \dot{A}_{\nu}} = \dot{A}^{\nu} , \qquad \text{(20.39)}
```

and the Hamiltonian density,

<a id="eq-20.40"></a>

```math
\mathcal{H} = \frac{1}{2} \dot{A}_{\nu} \dot{A}^{\nu} + \frac{1}{2} \partial_{i} A_{\nu} \, \partial_{i} A^{\nu} , \qquad \text{(20.40)}
```

just as for four independent massless scalar fields, with the equation of motion

<a id="eq-20.41"></a>

```math
\partial^{2} A^{\nu} = 0 . \qquad \text{(20.41)}
```

So we can completely take over what we did for the massless scalar field and write down the answer. We ran out of time here; this is done in the next lecture.

But then we have a problem. In the Coulomb gauge we found only two physical degrees of freedom, and here we have four. Somehow we have to get rid of two of them. In the next lecture we will find the ways to do so.

---

[← Lecture 19 Notes](22a-lecture-19-notes.md) · [Contents](00-contents.md) · [Lecture 20: transcript](23-lecture-20-maxwell-theory-and-its-canonical-quantization.md) · [Lecture 21 Notes →](24a-lecture-21-notes.md)
