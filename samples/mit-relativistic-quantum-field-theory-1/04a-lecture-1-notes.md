<!-- pdf2md:added -->
[Contents](00-contents.md) · [Lecture 1: transcript](04-lecture-1-classical-field-theories-and-principle-of-locality.md) · [Lecture 2 Notes →](05a-lecture-2-notes.md)

---

# Lecture 1 Notes

<sup>Lecture 1 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=xQFgk-nEihg), the text between them is rewritten from the [transcript](04-lecture-1-classical-field-theories-and-principle-of-locality.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-1-feb-6-2023"></a>Lecture 1 (Feb. 6, 2023)

_Principle of locality, concept of classical fields, different types of fields, action principle, classical equations of motion, examples of classical field theories._

<a id="s-1-1"></a>

## 1.1 The Goal of the Course

<sup>[▶ 0:10](https://www.youtube.com/watch?v=xQFgk-nEihg&t=10s)</sup>

The goal of this class is to develop the concepts, the formalism and the techniques for the quantum dynamics of fields.

Maxwell's equations describe fully the classical dynamics of electric and magnetic fields. But we live in a quantum world, so the electric and magnetic fields should also be treated in quantum language. Once that is done, one gets the concept of the photon: the fundamental particle which mediates the electromagnetic interaction. The physical picture is completely different from the classical one. One goal of the class is to understand quantum electrodynamics, and that is where the class will end.

Quantum field theory is just as important for the other interactions in nature. Of the four fundamental interactions, three are described by quantum field theory completely. It can also be used to describe quantum gravity: at the moment it does not offer a complete description, but its techniques can be used for understanding certain questions of quantum gravity.

Although quantum field theory was initially developed for particle physics, over the years it has found applications in many other branches of physics: condensed matter, statistical physics, and so on. It is fair to say that it has become a universal language of theoretical physics, and anyone serious about theoretical physics needs to master it. Even for someone interested only in atomic physics or statistical physics, the concepts of field theory are very important; and for experimentalists, a basic understanding of it goes a long way in appreciating recent theoretical developments and in communicating with theorists.

This class is the first of a three-semester sequence. This semester mostly develops the fundamental concepts; Quantum Field Theory II and III are more about technical developments. The class can be viewed as standing alone: it is just enough to get the basic idea of the quantum theory of fields.

<a id="s-1-2"></a>

## 1.2 How to Learn Quantum Field Theory

<sup>[▶ 5:29](https://www.youtube.com/watch?v=xQFgk-nEihg&t=329s)</sup>

Quantum field theory has a reputation of being a very difficult subject. With hindsight, and from teaching it at various levels over many years, the lecturer assures us that it is not difficult at all, if one learns it in the right way. Of course, nothing is difficult if learned in the right way, so in a sense these are empty words. But keep them in mind: whenever something seems too hard, the reason may be that one has to change one's perspective.

A common complaint is that quantum field theory involves a lot of calculations. That is true, a fact of life that cannot be avoided, but it is not what makes the subject difficult. A complicated calculation can be gone through from one line to the next by anyone who is careful and patient enough. The difficulty, for most people, is at the conceptual level: this is not an intuitive subject, not something one can understand just by thinking. It is a little like quantum mechanics, where intuition was developed slowly by working through many examples. That is why the exercises, and really working through them, are so important.

Three pieces of advice for developing good intuition:

1. **Quantum field theory is essentially quantum mechanics, but with an infinite number of degrees of freedom.** In a quantum mechanics class one always treats a finite number of degrees of freedom. An infinite number makes a difference (more is different), sometimes a conceptual difference, and that is why quantum field theory is sometimes unintuitive. That said, many of the difficulties one meets when learning quantum field theory are not due to quantum field theory itself, but to a gap in one's understanding of quantum mechanics. Whenever something is not understood, step back and ask: can this difficulty be formulated in quantum mechanics with only a finite number of degrees of freedom? Often it can, and then one should be able to settle it oneself. The lecturer, when learning the subject, was stuck at a certain point for a long time, and later realized that it was only because he had not understood the Heisenberg picture of quantum mechanics very well; once he did, the difficulties went away. They had nothing to do with quantum field theory. That is why [problem set 1](39-problem-set-1.md) makes us familiar with the Heisenberg picture.

2. **Formalism is designed to solve concrete physical problems.** Quantum field theory has a lot of formalism, and sometimes the subject seems very formal. But any formalism in physics, however abstract, was designed to answer some very concrete physical questions. If one understands which concrete questions quantum field theory was designed to solve, one gets a very good perspective on the formalism: why people do this trick or that trick. Once the questions are understood, the formalism becomes much easier to understand.

3. **Intuition is built through experience, through examples.** After finishing a problem of a problem set, or an example from class, always look back at it and ask: what did I learn from this problem? Thinking it through again is a very good way to learn from experience and to develop intuition.

In a graduate course like this one, most things are learned outside the class. The purpose of the lectures is to give a guide, to emphasize the conceptual picture and the physical intuition. Sometimes details are left to be finished in the problem sets, and sometimes a problem set has problems that were not fully discussed in lecture. The problem sets are an important part of learning new things, not just practice.

**A warning about notation.** The notation used in these lectures differs from that of the recommended books (Peskin and Weinberg), and so does the order of presentation. This is annoying, but there is no perfect textbook and no set of notations that everybody uses.

<a id="s-1-3"></a>

## 1.3 The Principle of Locality

<sup>[▶ 14:30](https://www.youtube.com/watch?v=xQFgk-nEihg&t=870s)</sup>

Chapter 1 of the course is about why we consider quantum field theory. We first talk a little about classical field theories, to set the stage for quantum field theories. The first important concept is the **principle of locality**.

In Newtonian mechanics there is **action at a distance**. Gravity is exerted by the Sun on the Earth, although they are very far apart; the same holds for the Coulomb interaction between charged particles. In the 19th century came the principle of locality, formulated by Faraday around 1830: _all points in space participate in a physical process; effects propagate from a point to neighboring points._

With the principle of locality there is no action at a distance: an action is always conveyed from one point to another by propagating through space.

**1.3.1 Fields**

<sup>[▶ 17:50](https://www.youtube.com/watch?v=xQFgk-nEihg&t=1070s)</sup>

Fields are the mathematical device, or vehicle, through which the principle of locality is at work. The main idea of a field is that we associate with each point in space a dynamical variable (or several dynamical variables).

**Example 1: electric and magnetic fields.** The electric field is defined in all of space: at each point $`\vec{x}`$ there is an electric field, which can also depend on time. The same holds for the magnetic field. We write

<a id="eq-1.1"></a>

```math
\vec{E}_{\vec{x}} ( t ) \equiv \vec{E} ( \vec{x} , t ) , \qquad \vec{B}_{\vec{x}} ( t ) \equiv \vec{B} ( \vec{x} , t ) . \qquad \text{(1.1)}
```

Normally one writes the right-hand sides. The left-hand sides are written to emphasize that in the definition of a field, space and time play very different roles. The spatial point $`\vec{x}`$ is a **label**: at each point $`\vec{x}`$ we have an electric field. The time $`t`$ describes the evolution, the change, of that electric field. Here one should always view the $`\vec{x}`$ as labels.

The evolution of the electric and magnetic fields is described by Maxwell's equations,

<a id="eq-1.2"></a>

```math
\begin{aligned} \nabla \cdot \vec{B} &= 0 , & \nabla \cdot \vec{E} &= 4 \pi \rho , \\ \frac{\partial \vec{B}}{\partial t} &= - \nabla \times \vec{E} , & \nabla \times \vec{B} &= 4 \pi \vec{J} + \frac{\partial \vec{E}}{\partial t} . \end{aligned} \qquad \text{(1.2)}
```

This is the differential form of the equations. We take the trouble of writing them down because this set of equations exemplifies the principle of locality perfectly. The equations involve only the values of the electric and the magnetic field at a single point: if one term is at the point $`\vec{x}`$, so is every other; one never has $`\vec{x}`$ in one place and some other point $`\vec{y}`$ in another. These are what we call **local equations**: they contain only $`\vec{E}`$ and $`\vec{B}`$ (and the charge density and the current density) at the same point, with a finite number of derivatives. The derivatives are the key: a derivative relates a point to its neighboring points, and that is how effects propagate from point to point.

**Example 2: Einstein's gravity.** Another example of locality, which we do not go into here, is Einstein's general relativity. There the dynamical variable is the spacetime metric, an object with two spacetime indices,

<a id="eq-1.3"></a>

```math
g_{\mu \nu} ( \vec{x} , t ) . \qquad \text{(1.3)}
```

The Einstein equations are equations for this object, and again they are local: they depend only on $`g_{\mu \nu}`$ evaluated at one point, with a finite number of derivatives. In Einstein's gravity there is no longer action at a distance; the effect of gravity is propagated through spacetime.

These two examples exemplify the principle of locality. In fact the principle plays a very important role in formulating such equations: as we will see very soon, it constrains significantly the theories one can write down. It is a very powerful principle.

From the questions:

- Nonlocal equations can be written down, but it is believed that the fundamental equations of nature are all local. So far, the equations governing all four fundamental interactions are local.
- In [(1.3)](#eq-1.3) the arguments $`\vec{x}`$ and $`t`$ are written separately for the same reason as in [(1.1)](#eq-1.1): to emphasize the different roles of $`\vec{x}`$ and $`t`$ when one thinks in terms of fields. In Einstein's theory the two are of course treated in the same way, and in relativistic theories they play equal roles.

<a id="s-1-4"></a>

## 1.4 Types of Fields and Conventions

<sup>[▶ 27:34](https://www.youtube.com/watch?v=xQFgk-nEihg&t=1654s)</sup>

**1.4.1 Types of Fields**

Fields are distinguished by what is defined at each point:

<a id="eq-1.4"></a>

```math
\begin{aligned} \text{scalar:} \quad & \phi ( \vec{x} , t ) \\ \text{vector:} \quad & \vec{E} ( \vec{x} , t ) , \ \vec{B} ( \vec{x} , t ) , \qquad A_{\mu} ( x^{\nu} ) \\ \text{tensor:} \quad & g_{\mu \nu} ( x^{\lambda} ) \\ \text{spinor:} \quad & \psi_{\alpha} ( \vec{x} , t ) \end{aligned} \qquad \text{(1.4)}
```

A **scalar** field is a quantity with only one value at a given point; the temperature is an example. $`\vec{E}`$ and $`\vec{B}`$ are examples of a **vector** field: at each point there is a vector. They are written here in three-dimensional notation. In relativistic theories one can also use four-vector notation: the vector potential $`A_{\mu}`$ is a four-vector, and space and time are combined into a four-vector $`x^{\nu}`$; at each point one then has a four-vector. The metric is an example of a **tensor** field: at each point there is an object with two indices, again written in relativistic notation. Later we will also see **spinor** fields $`\psi_{\alpha}`$, where $`\alpha`$ is another kind of index, to be defined later.

**1.4.2 Conventions**

<sup>[▶ 29:50](https://www.youtube.com/watch?v=xQFgk-nEihg&t=1790s)</sup>

The index $`\mu`$ always runs from 0 to 3. When we write just $`x`$, it means the four-vector $`x^{\mu}`$; $`\vec{x}`$ always denotes the spatial vector, and a spatial index is always denoted by $`i`$:

<a id="eq-1.5"></a>

```math
\mu = 0 , 1 , 2 , 3 , \qquad x = x^{\mu} = ( c t , \vec{x} ) = ( c t , x^{i} ) . \qquad \text{(1.5)}
```

The derivative is

<a id="eq-1.6"></a>

```math
\partial_{\mu} = \left( \frac{1}{c} \partial_{t} , \nabla \right) , \qquad \text{(1.6)}
```

and a four-vector is written, with the same convention,

<a id="eq-1.7"></a>

```math
A_{\mu} = ( A_{0} , \vec{A} ) = ( A_{0} , A_{i} ) . \qquad \text{(1.7)}
```

This is the last time that the speed of light is written. From now on, for notational convenience,

<a id="eq-1.8"></a>

```math
c = 1 , \qquad \hbar = 1 . \qquad \text{(1.8)}
```

<a id="s-1-5"></a>

## 1.5 The Action Principle

<sup>[▶ 31:20](https://www.youtube.com/watch?v=xQFgk-nEihg&t=1880s)</sup>

**1.5.1 In Classical Mechanics**

Recall the motion of a particle in one dimension. One introduces the action, the time integral of the Lagrangian, which is a function of the variable $`x`$, of $`\dot{x}`$ and of time:

<a id="eq-1.9"></a>

```math
S = \int d t \, L ( x , \dot{x} , t ) . \qquad \text{(1.9)}
```

The canonical momentum, and the Hamiltonian obtained from the Lagrangian by a Legendre transform, are

<a id="eq-1.10"></a>

```math
p = \frac{\partial L}{\partial \dot{x}} , \qquad H = p \dot{x} - L . \qquad \text{(1.10)}
```

The equation of motion is obtained by extremizing $`S [ x ( t ) ]`$, considered as a functional of the trajectory.

**1.5.2 In Field Theory**

<sup>[▶ 32:45](https://www.youtube.com/watch?v=xQFgk-nEihg&t=1965s)</sup>

For a field theory we again define the action $`S`$ as the time integral of a Lagrangian $`L`$. From the principle of locality, the form of $`L`$ is significantly constrained. It must have the form

<a id="eq-1.11"></a>

```math
L = \int d^{3} x \; \mathcal{L} ( \phi_{a} , \partial_{t} \phi_{a} , \partial_{i} \phi_{a} ) , \qquad \text{(1.11)}
```

an integral over all spatial directions, where:

1. $`\phi_{a} ( \vec{x} , t )`$ is a shorthand notation for general fields. The index $`a`$ labels the different fields, whatever fields there are: it can label several scalar fields, and it can also stand for spacetime indices, as in $`A_{\mu}`$.

2. $`\mathcal{L}`$ is a **function** of $`\phi_{a}`$ and of its derivatives $`\partial_{t} \phi_{a}`$, $`\partial_{i} \phi_{a}`$. This is the key point: $`\mathcal{L}`$ depends only on the value of $`\phi_{a}`$ and its derivatives at a single point $`\vec{x}`$, and then one integrates over all $`\vec{x}`$.

$`\mathcal{L}`$ is called the **Lagrangian density**.

**1.5.3 Remarks: Why the Lagrangian Must Have This Form**

<sup>[▶ 37:23](https://www.youtube.com/watch?v=xQFgk-nEihg&t=2243s)</sup>

(i) **Locality implies that $`L`$ involves only a single integral.** Locality does not allow a term such as

<a id="eq-1.12"></a>

```math
L = \cdots + \int d^{3} x \, d^{3} y \; \phi ( \vec{x} , t ) \, \phi ( \vec{y} , t ) , \qquad \text{(1.12)}
```

which involves $`\phi`$ at different points. If the Lagrangian had such a term, the equations of motion (derived in [Section 1.7](#s-1-7)) would not be local: the behavior of the field at one point would be influenced by the field at some point far away. Locality is a strong constraint. If one gives it up, the Lagrangian can in principle be arbitrarily complicated, with as many integrals as one wants. Because of locality, only this simple form is allowed: one integral of a function.

(ii) **Only the first derivative in time is allowed**, so that the equations of motion contain only two time derivatives. If the Lagrangian involved second derivatives in time, the equations of motion would involve more than two. This constraint comes from experience, and it is the same reason for which $`L ( x , \dot{x} , t )`$ in [(1.9)](#eq-1.9) contains only the first derivative in time: in real life, what happens in an experiment is determined by initial conditions that specify only the position and the velocity. An equation of motion with more than two time derivatives would need more initial conditions.

In principle, an arbitrary number of derivatives in the spatial directions is allowed. But most of the time we will restrict ourselves to field theories in special relativity, which are Lorentz invariant. In a Lorentz-invariant theory, space and time can be transformed into each other and play equal roles: if there is only a single derivative in time, there are only single derivatives in space. All the examples we will see have only first derivatives in the spatial directions. Non-relativistic systems can certainly have higher spatial derivatives.

<a id="s-1-6"></a>

## 1.6 Canonical Momentum and Hamiltonian

<sup>[▶ 42:40](https://www.youtube.com/watch?v=xQFgk-nEihg&t=2560s)</sup>

As in classical mechanics, we can now introduce the canonical momentum and the Hamiltonian.

Remember that $`\vec{x}`$ is just a label. (The notation is unfortunate: in [(1.9)](#eq-1.9), $`x`$ is the dynamical variable; here it is only a label.) One can view the theory as having an infinite number of degrees of freedom $`\phi_{a}`$, each labeled by $`\vec{x}`$. For each of them we introduce its canonical momentum, denoted by a capital $`\Pi`$: the **canonical momentum density**

<a id="eq-1.13"></a>

```math
\Pi_{a} ( \vec{x} , t ) = \frac{\partial \mathcal{L}}{\partial \dot{\phi}_{a} ( \vec{x} , t )} , \qquad \dot{\phi}_{a} = \partial_{t} \phi_{a} . \qquad \text{(1.13)}
```

This is the direct generalization of $`p = \partial L / \partial \dot{x}`$ in [(1.10)](#eq-1.10). It is evaluated at each point in space, so it also depends on $`\vec{x}`$ and $`t`$. It is called a momentum density because $`\mathcal{L}`$ is a Lagrangian density.

In the same way, associated with each degree of freedom, we define the **Hamiltonian density**

<a id="eq-1.14"></a>

```math
\mathcal{H} = \dot{\phi}_{a} \Pi_{a} - \mathcal{L} , \qquad \text{(1.14)}
```

where again everything is defined at the same spatial point. The index $`a`$ is summed here. We always use the Einstein convention: all repeated indices are understood to be summed, however many components there are.

The **Hamiltonian** is the integral over all of space, which is essentially the sum over all the degrees of freedom:

<a id="eq-1.15"></a>

```math
H = \int d^{3} x \; \mathcal{H} . \qquad \text{(1.15)}
```

<a id="s-1-7"></a>

## 1.7 Equations of Motion

<sup>[▶ 46:55](https://www.youtube.com/watch?v=xQFgk-nEihg&t=2815s)</sup>

Classical field theory is just classical mechanics generalized to an infinite number of degrees of freedom: with each point in space, some degrees of freedom are associated. The equations of motion are found as in classical mechanics, by extremizing the action:

<a id="eq-1.16"></a>

```math
\delta S = 0 , \qquad S = \int d t \, L = \int d^{4} x \; \mathcal{L} ( \phi_{a} , \partial_{\mu} \phi_{a} ) . \qquad \text{(1.16)}
```

Here $`\mathcal{L}`$ is written in a more relativistic notation, with the time and space derivatives combined into $`\partial_{\mu} \phi_{a}`$, assuming that there are only first derivatives in time and in space. The generalization to more spatial derivatives is straightforward.

Because of locality, the Lagrangian density is just an ordinary function of $`\phi_{a}`$ and its derivatives, so the variation is done in a straightforward way:

<a id="eq-1.17"></a>

```math
0 = \delta S = \int d^{4} x \left[ \frac{\partial \mathcal{L}}{\partial \phi_{a}} \, \delta \phi_{a} + \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \, \delta ( \partial_{\mu} \phi_{a} ) \right] . \qquad \text{(1.17)}
```

Here $`\delta`$ denotes an arbitrary variation, and the repeated indices $`a`$ and $`\mu`$ are summed. The variation and the derivative are independent operations, so they can be exchanged:

<a id="eq-1.18"></a>

```math
\delta ( \partial_{\mu} \phi_{a} ) = \partial_{\mu} \delta \phi_{a} . \qquad \text{(1.18)}
```

The second term of [(1.17)](#eq-1.17) is a little awkward, because it involves the derivative of $`\delta \phi_{a}`$. We integrate it by parts:

<a id="eq-1.19"></a>

```math
0 = \int d^{4} x \left[ \frac{\partial \mathcal{L}}{\partial \phi_{a}} - \partial_{\mu} \left( \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \right) \right] \delta \phi_{a} ( x^{\mu} ) + \text{boundary terms} . \qquad \text{(1.19)}
```

The boundary terms come from the integration by parts and are proportional to $`\delta \phi_{a}`$. We do not go into the details here: we always assume boundary conditions, and choose $`\delta \phi_{a}`$, such that the boundary terms vanish.

What remains has to be zero for any variation: $`\delta \phi_{a} ( x^{\mu} )`$ can be any function of $`x`$. The only way this can happen is that the prefactor vanishes:

<a id="eq-1.20"></a>

```math
\frac{\partial \mathcal{L}}{\partial \phi_{a}} - \partial_{\mu} \left( \frac{\partial \mathcal{L}}{\partial ( \partial_{\mu} \phi_{a} )} \right) = 0 . \qquad \text{(1.20)}
```

This is the general equation of motion of a classical field theory.

<a id="s-1-8"></a>

## 1.8 Examples of Classical Field Theories

<sup>[▶ 53:15](https://www.youtube.com/watch?v=xQFgk-nEihg&t=3195s)</sup>

**1.8.1 Two Restrictions**

From now on we make two restrictions, for simplicity. Most of our discussion can be generalized beyond them, and we will say a little more about both later.

1. We restrict ourselves to field theories that are **translationally invariant**: there is no special spacetime point in the theory. An experiment done in Boston is the same as one done in Washington, DC. If a theory is not translation invariant, an experiment in Boston gives something different from one in New York.

2. We assume that the theory is **Lorentz invariant**. Some condensed matter applications do not have Lorentz symmetry, but techniques similar to those we are going to talk about can be applied there.

We now give some simple examples of classical field theories that satisfy these two conditions.

**1.8.2 Maxwell Theory**

<sup>[▶ 55:00](https://www.youtube.com/watch?v=xQFgk-nEihg&t=3300s)</sup>

The dynamical variables are the components of the four-vector potential $`A_{\mu} ( x )`$. (We often suppress the index on $`x`$; it is then the four-vector.) From $`A_{\mu}`$ we define the field strength

<a id="eq-1.21"></a>

```math
F_{\mu \nu} = \partial_{\mu} A_{\nu} - \partial_{\nu} A_{\mu} , \qquad \text{(1.21)}
```

from which $`\vec{E}`$ and $`\vec{B}`$ can be obtained. The action of electromagnetism is

<a id="eq-1.22"></a>

```math
S_{\text{EM}} = \int d^{4} x \left( - \frac{1}{4} F_{\mu \nu} F^{\mu \nu} \right) . \qquad \text{(1.22)}
```

This is the action without charged matter. Varying it gives the equations of motion, which are the Maxwell equations without sources: the vacuum Maxwell equations. The action has the form discussed above, corresponding to a local theory: a single integral over spacetime.

**1.8.3 Einstein Gravity**

<sup>[▶ 57:30](https://www.youtube.com/watch?v=xQFgk-nEihg&t=3450s)</sup>

Einstein gravity is another classical field theory. Its action is

<a id="eq-1.23"></a>

```math
S = \frac{1}{16 \pi G_{N}} \int d^{4} x \, \sqrt{- g} \; R , \qquad \text{(1.23)}
```

where $`G_{N}`$ is Newton's constant, $`g`$ refers to the metric, and $`R`$ is the Ricci scalar. It does not matter if Einstein's theory is not familiar: the action is written down only to show that this, too, is a local theory, involving a single spacetime integral of some quantities.

**1.8.4 Scalar Field Theory**

<sup>[▶ 58:25](https://www.youtube.com/watch?v=xQFgk-nEihg&t=3505s)</sup>

The simplest field theories are the scalar field theories. In Maxwell theory the dynamical variable is a vector field (at each spacetime point there is a vector), and in Einstein gravity it is a tensor, something still more complicated. The simplest case is a scalar: a single-valued quantity at each spacetime point.

We consider the simplest case, a **real-valued** scalar field $`\phi ( x )`$. (One can also consider complex values.) In real life there are many examples of scalar fields. The celebrated Higgs field, discovered a number of years ago, is a real scalar field; and the pions can be considered as excitations of a scalar field.

The simplest family of actions for a scalar field has the form

<a id="eq-1.24"></a>

```math
S = \int d^{4} x \left[ - \frac{1}{2} \partial_{\mu} \phi \, \partial^{\mu} \phi - V ( \phi ) \right] . \qquad \text{(1.24)}
```

One can argue that this is essentially the most general action compatible with locality, with translation symmetry and with Lorentz symmetry. The Lorentz indices of the derivatives are contracted, which guarantees that the theory is Lorentz invariant. $`V ( \phi )`$ is some function of $`\phi`$; in general we can take it to be a polynomial.

Translation symmetry means that an experiment in this theory is the same everywhere. It implies that **all parameters in $`V ( \phi )`$ must be constants**. They cannot depend on spacetime: if some parameter did, different spacetime points would behave differently, and the theory would not be translation invariant.

**1.8.5 Momentum, Hamiltonian and Equation of Motion of the Scalar Field**

<sup>[▶ 1:02:50](https://www.youtube.com/watch?v=xQFgk-nEihg&t=3770s)</sup>

Let us work this theory out in a little more detail. The Lagrangian density $`\mathcal{L}`$ is the expression inside the bracket of [(1.24)](#eq-1.24). There is only a single field, so there is no index $`a`$. The momentum density is

<a id="eq-1.25"></a>

```math
\Pi ( x ) = \frac{\partial \mathcal{L}}{\partial \dot{\phi}} = \dot{\phi} ( x ) , \qquad \text{(1.25)}
```

because, expanding the four-vector notation,

<a id="eq-1.26"></a>

```math
\partial_{\mu} \phi \, \partial^{\mu} \phi = - \dot{\phi}^{2} + ( \nabla \phi )^{2} . \qquad \text{(1.26)}
```

> [!NOTE]
> **Note by Claude.** The metric is not stated in this lecture. [(1.26)](#eq-1.26) shows which one is used: $`\eta_{\mu \nu} = \mathrm{diag} ( - 1 , + 1 , + 1 , + 1 )`$, so that $`\partial^{\mu} = ( - \partial_{t} , \nabla )`$. The lecturer says at the start of [Lecture 2](05-lecture-2-symmetries-and-conservation-laws.md) that he forgot to mention it here, and that this convention is always used in the course.

The Hamiltonian density, expressed in terms of the momentum, is

<a id="eq-1.27"></a>

```math
\mathcal{H} = \Pi \dot{\phi} - \mathcal{L} = \frac{\Pi^{2}}{2} + \frac{1}{2} ( \nabla \phi )^{2} + V ( \phi ) . \qquad \text{(1.27)}
```

Applying the general equation of motion [(1.20)](#eq-1.20), one finds

<a id="eq-1.28"></a>

```math
\partial^{2} \phi - \frac{\partial V}{\partial \phi} = 0 , \qquad \partial^{2} \equiv \partial_{\mu} \partial^{\mu} = - \partial_{t}^{2} + \nabla^{2} , \qquad \text{(1.28)}
```

where $`\partial^{2}`$ is a shorthand notation.

> [!NOTE]
> **Note by Claude.** The step that the lecture leaves out: for [(1.24)](#eq-1.24), $`\partial \mathcal{L} / \partial \phi = - \partial V / \partial \phi`$ and $`\partial \mathcal{L} / \partial ( \partial_{\mu} \phi ) = - \partial^{\mu} \phi`$, so [(1.20)](#eq-1.20) reads $`- \partial V / \partial \phi + \partial_{\mu} \partial^{\mu} \phi = 0`$.

**1.8.6 Simple Examples of $`V`$**

<sup>[▶ 1:05:20](https://www.youtube.com/watch?v=xQFgk-nEihg&t=3920s)</sup>

The simplest $`V`$ of all would be a constant, but a constant does not do anything. So the simplest case is a linear term,

<a id="eq-1.29"></a>

```math
V ( \phi ) = f \phi \quad \Longrightarrow \quad \partial^{2} \phi = f . \qquad \text{(1.29)}
```

From translation symmetry, $`f`$ has to be a constant; if it depended on spacetime, it would violate the translation symmetry. Here $`f`$ is a constant source for $`\phi`$. We call $`f`$ an **external force**, and say that the system has an external force: if $`f`$ is nonzero, $`\phi`$ cannot be zero. A nonzero $`\phi`$ is always generated; in a sense, $`\phi`$ is always excited.

Normally we are interested in the situation without an external force, in which the system develops on its own. Then the next simplest function of $`\phi`$ is quadratic,

<a id="eq-1.30"></a>

```math
V ( \phi ) = \frac{1}{2} m^{2} \phi^{2} , \qquad \text{(1.30)}
```

where $`m^{2}`$ has to be a constant, again from translation symmetry. The equation of motion is then

<a id="eq-1.31"></a>

```math
\partial^{2} \phi - m^{2} \phi = 0 . \qquad \text{(1.31)}
```

This is a very famous equation, the **Klein–Gordon equation**. Next time we will see very quickly why it is famous. It corresponds to the simplest field theory we can consider.

One can go on to more complicated field theories, with $`V ( \phi )`$ a higher polynomial or a more complicated function. But keep in mind that the quadratic $`V`$ is special: because $`V`$ is a square, [(1.31)](#eq-1.31) is a linear equation. Whenever $`V`$ is not linear or quadratic in $`\phi`$, the equation of motion is nonlinear, and then the story becomes complicated, as it always does with nonlinear equations. The theory with [(1.30)](#eq-1.30) is the simplest theory we will consider.

---

[Contents](00-contents.md) · [Lecture 1: transcript](04-lecture-1-classical-field-theories-and-principle-of-locality.md) · [Lecture 2 Notes →](05a-lecture-2-notes.md)
